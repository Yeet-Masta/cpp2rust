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
pub static mut memory_order_seq_cst_0: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
pub unsafe fn __cpp2rust_clear_padding_1(value: LvalueRef<S>) {
    let value = value.as_ptr() as *mut S;
    {
        let __p = (value) as *mut u8;
        __p.add(1).write_bytes(0, 1);
    };
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<S>) {
        let value = value.as_ptr() as *mut S;
        std___cpp2rust_atomic_object_S_::constructor_2(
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
pub struct std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    pub __base: std___cpp2rust_atomic_object_S_,
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> S {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__;
        let mut value: S =
            *std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(&raw const (*this).__base));
        ((&mut value as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).write(
            ::libcc2rs::atomic_load_unsafe(
                (std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            ),
        );
        return value;
    }
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        mut desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__;
        let expected = expected.as_ptr() as *mut S;
        __cpp2rust_clear_padding_1(LvalueRef::bind(expected));
        __cpp2rust_clear_padding_1(LvalueRef::bind(&mut desired));
        {
            return ::libcc2rs::atomic_compare_exchange_unsafe(
                (std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
                (expected).cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
                ((&mut desired as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).read(),
            );
        }
        let mut found: S = *expected;
        'loop_: while !(::libcc2rs::atomic_compare_exchange_unsafe(
            (std___cpp2rust_atomic_object_S_::__object(LvalueRef::bind(&raw const (*this).__base)))
                .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            (&mut found as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            ((&mut desired as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).read(),
        )) {
            let mut value: S = found;
            __cpp2rust_clear_padding_1(LvalueRef::bind(&mut value));
            if ({
                let sa = core::slice::from_raw_parts(
                    ((&mut value as *mut S) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<S>(),
                );
                let sb = core::slice::from_raw_parts(
                    ((expected) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<S>(),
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
                    let mut __tmp_1 = { (&mut found as *mut S) as *const ::libc::c_void };
                    if (::std::mem::size_of::<S>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_1,
                            __tmp_0,
                            ::std::mem::size_of::<S>(),
                        )
                    }
                    (__tmp_0)
                };
                return false;
            }
        }
        return true;
    }
    pub unsafe fn compare_exchange_weak_10(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        mut desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this =
            this.as_ptr() as *const std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__;
        let expected = expected.as_ptr() as *mut S;
        return std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_strong_8 ( LvalueRef::bind(this ) , LvalueRef ::bind ( expected ) , desired ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , ) ;
    }
}
impl Default for std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__ {
                __base: <std___cpp2rust_atomic_object_S_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<S>) {
        let value = value.as_ptr() as *mut S;
        std___cpp2rust_atomic_reference_S_::constructor_1(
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
pub struct std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    pub __base: std___cpp2rust_atomic_reference_S_,
}
impl std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__ {
    pub unsafe fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<S>,
        mut desired: S,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__;
        let expected = expected.as_ptr() as *mut S;
        __cpp2rust_clear_padding_1(LvalueRef::bind(expected));
        __cpp2rust_clear_padding_1(LvalueRef::bind(&mut desired));
        {}
        let mut found: S = *expected;
        'loop_: while !(::libcc2rs::atomic_compare_exchange_unsafe(
            (std___cpp2rust_atomic_reference_S_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )))
            .cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            (&mut found as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>(),
            ((&mut desired as *mut S).cast::<[::std::mem::MaybeUninit<u8>; 4]>()).read(),
        )) {
            let mut value: S = found;
            __cpp2rust_clear_padding_1(LvalueRef::bind(&mut value));
            if ({
                let sa = core::slice::from_raw_parts(
                    ((&mut value as *mut S) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<S>(),
                );
                let sb = core::slice::from_raw_parts(
                    ((expected) as *const ::libc::c_void) as *const u8,
                    ::std::mem::size_of::<S>(),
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
                    let mut __tmp_2 = { (expected) as *mut ::libc::c_void };
                    let mut __tmp_3 = { (&mut found as *mut S) as *const ::libc::c_void };
                    if (::std::mem::size_of::<S>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            __tmp_3,
                            __tmp_2,
                            ::std::mem::size_of::<S>(),
                        )
                    }
                    (__tmp_2)
                };
                return false;
            }
        }
        return true;
    }
}
static mut __refers_4: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_S_ {
    value_: S,
}
impl std___cpp2rust_atomic_object_S_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<S>) {
        let value = value.as_ptr() as *mut S;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_1(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut S {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_S_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut S;
    }
}
impl Default for std___cpp2rust_atomic_object_S_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_S_ {
                value_: <S>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_S_ {
    pub __base: std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__,
}
impl std_atomic_S_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: S) {
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
impl Default for std_atomic_S_ {
    fn default() -> Self {
        unsafe {
            std_atomic_S_ {
                __base: <std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__>::default(
                ),
            }
        }
    }
}
static mut __refers_5: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_reference_S_ {
    object_: *mut S,
}
impl std___cpp2rust_atomic_reference_S_ {
    unsafe fn constructor_1(this: *mut Self, object: LvalueRef<S>) {
        let object = object.as_ptr() as *mut S;
        (&raw mut (*this).object_).write(object);
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut S {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_reference_S_;
        return ::libcc2rs::volatile_load_unsafe((&(*this).object_ as *const *mut S).cast_mut());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_atomic_ref_S_ {
    pub __base: std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__,
}
impl std_atomic_ref_S_ {
    pub unsafe fn constructor_1(this: *mut Self, object: LvalueRef<S>) {
        let object = object.as_ptr() as *mut S;
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(object),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut num_7: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_9: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000000000_ {
    __empty: EmptyObject,
}
pub static mut num_11: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_12: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_13: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_14: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1_ {
    __empty: EmptyObject,
}
pub static mut num_15: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((60_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_16: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60__1_ {
    __empty: EmptyObject,
}
pub static mut num_17: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((3600_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_18: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600__1_ {
    __empty: EmptyObject,
}
pub static mut num_19: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((86400_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_20: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_86400__1_ {
    __empty: EmptyObject,
}
pub static mut num_21: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_22: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (86400 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__86400_ {
    __empty: EmptyObject,
}
pub static mut num_24: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_25: libcc2rs::LazyStatic<i64> =
    libcc2rs::LazyStatic::new(|| unsafe { (60 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__60_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_4: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = duration_cast_27 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_5: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_5 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_6: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = duration_cast_28 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_7: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = duration_cast_29 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_8: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = duration_cast_30 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
        (*this).count_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_9: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_9 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_10: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_10 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        return {
            temporary!(__tmp_11: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_11 = std_chrono_duration_values_long_::max()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_12: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = duration_cast_31 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_3(this: *mut Self, count: LvalueRef<Const<u32>>) {
        let count = count.as_ptr() as *const u32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        return {
            temporary!(__tmp_13: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_13 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_31556952__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_31556952__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_2629746__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_2629746__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        return (*this).count_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).since_epoch_).write(std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) ); } pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_).write(std_chrono_duration_long__std_ratio_1__1__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
        return (*this).since_epoch_;
    }
    pub unsafe fn min()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_14: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_14 = std_chrono_duration_long__std_ratio_1__1__::min ( ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn max()
    -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        return {
            temporary!(__tmp_15: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_15 = std_chrono_duration_long__std_ratio_1__1__::max ( ) ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl
    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).since_epoch_)
            .write(std_chrono_duration_long__std_ratio_86400__1__::zero());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        return (*this).since_epoch_;
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__ >>, ) -> LvalueRef<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >{
        let this =  this.as_ptr() as *mut std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        std_chrono_duration_long__std_ratio_86400__1__::operator_add_assign(
            LvalueRef::bind(&raw mut (*this).since_epoch_),
            LvalueRef::bind(d),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
{
    since_epoch_: std_chrono_duration_long__std_ratio_86400__1__,
}
impl std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).since_epoch_).write(*d);
    }
    pub unsafe fn time_since_epoch(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_86400__1__ {
        let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        return (*this).since_epoch_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn max() -> i64 {
        return <i64>::MAX;
    }
    pub unsafe fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub unsafe fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_16: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_16 = if (1000000000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_27(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64)
                    } else {
                        if (1000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_28(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_29(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_20 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400 as i64) as i64)
                    } else {
                        if (86400 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_33(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_21 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_22 = if (86400 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((86400 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((86400 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_35(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_23 = if (60 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((60 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1 as i64) as i64))
                                / ((60 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_24: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_24 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600 as i64) as i64)
                    } else {
                        if (3600 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((3600 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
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
pub unsafe fn operator_add_36(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_25 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_26 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_27 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_37(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_28 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_29 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_30 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_38(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_31 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_32 = *a)))),
                    )) + (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_33 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_39(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_34 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_35 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_86400__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_36 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_40(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_37: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_37 = (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_38 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_39 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_41(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_40 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_41 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_42 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_eq_42(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_43 = *a))),
        ))) == (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_44 = *b))),
        )))
    };
}
pub unsafe fn operator_cmp_43(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_46: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_45 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_46 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_44(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_47: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_47 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_48 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_45(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_50: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_49,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_4_4(
                        &raw mut __tmp_49,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_50 = *b))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_46(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_51: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_51 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_52,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                        &raw mut __tmp_52,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}
pub unsafe fn operator_cmp_47(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_53: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_53,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(
                        &raw mut __tmp_53,
                        LvalueRef::bind(a)
                    )
                ))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_54 = *b))),
            ))),
        ))
    };
}
pub unsafe fn ceil_48(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut t: std_chrono_duration_long__std_ratio_1__1000000000__ =
        duration_cast_27(LvalueRef::bind(d));
    if libcc2rs::is_lt({
        let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &t;
        operator_cmp_46(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_55: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_55 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const t),
                        )) + (1_i64)
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn floor_49(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let mut t: std_chrono_duration_long__std_ratio_86400__1__ =
        duration_cast_34(LvalueRef::bind(d));
    if libcc2rs::is_gt({
        let _a: *const std_chrono_duration_long__std_ratio_86400__1__ = &t;
        operator_cmp_45(LvalueRef::bind(_a), LvalueRef::bind(d))
    }) {
        return {
            temporary!(__tmp_56: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_56 = (std_chrono_duration_long__std_ratio_86400__1__::count(
                            LvalueRef::bind(&raw const t),
                        )) - (1_i64)
                    )),
                );
                __v
            }
        };
    }
    return t;
}
pub unsafe fn floor_50(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_58: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_57 =   { temporary!(__tmp_58 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); floor_49 ( LvalueRef ::bind ( & mut __tmp_58 ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_51(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_60: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_59: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_59 =   { temporary!(__tmp_60 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_36 ( LvalueRef ::bind ( & mut __tmp_60 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_52(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_62: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_61 =   { temporary!(__tmp_62 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_37 ( LvalueRef ::bind ( & mut __tmp_62 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}pub unsafe fn operator_add_53 ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_64: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_63: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_63 =   { temporary!(__tmp_64 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_add_38 ( LvalueRef ::bind ( & mut __tmp_64 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_54(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___
{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_66: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_65 =   { temporary!(__tmp_66 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_39 ( LvalueRef ::bind ( & mut __tmp_66 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_55(
    t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ {
    let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_68: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_67 =   { temporary!(__tmp_68 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_40 ( LvalueRef ::bind ( & mut __tmp_68 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_56(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
    return {
        temporary!(__tmp_69: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_69 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_70 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_39(
                LvalueRef::bind(&mut __tmp_69),
                LvalueRef::bind(&mut __tmp_70),
            )
        }
    };
}
pub unsafe fn operator_sub_57(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_71: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_71 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_72 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_41(
                LvalueRef::bind(&mut __tmp_71),
                LvalueRef::bind(&mut __tmp_72),
            )
        }
    };
}
pub unsafe fn operator_eq_58(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_73: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_74: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_73 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_74 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_42(
                LvalueRef::bind(&mut __tmp_73),
                LvalueRef::bind(&mut __tmp_74),
            )
        }
    };
}
pub unsafe fn operator_cmp_59(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    return {
        temporary!(__tmp_75: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_75 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_76 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_43(
                LvalueRef::bind(&mut __tmp_75),
                LvalueRef::bind(&mut __tmp_76),
            )
        }
    };
}
pub unsafe fn operator_cmp_60(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_77: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_77 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_78 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_47(
                LvalueRef::bind(&mut __tmp_77),
                LvalueRef::bind(&mut __tmp_78),
            )
        }
    };
}
pub unsafe fn operator_cmp_61(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_79: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_80: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_79 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_80 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_cmp_44(
                LvalueRef::bind(&mut __tmp_79),
                LvalueRef::bind(&mut __tmp_80),
            )
        }
    };
}
pub unsafe fn __read_clock_62(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_81: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_81 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_63: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: EmptyObject,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_82: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_82 = __read_clock_62 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_84: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_83: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_83 = {
                        temporary!(__tmp_84 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_32(LvalueRef::bind(&mut __tmp_84))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_86: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_85: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_85, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_85, LvalueRef::bind(temporary!(__tmp_86, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_86, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_64: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_steady_clock {
    __empty: EmptyObject,
}
impl std_chrono_steady_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_87: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_87 = __read_clock_62 ( libc::CLOCK_MONOTONIC , ) ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_65 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_65,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
pub static mut npos_66: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_67(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_67(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_68(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_88: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_88 = 0 as libc::c_char);
                char_traits_eq_68(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_88),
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
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_eq_69(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_70(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_71(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn __invoke_72(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
pub unsafe fn __invoke_73(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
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
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_75()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_75()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_76()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_76()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_77(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_89: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_89 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_77(LvalueRef::bind(&mut __tmp_89), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_90 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_90,
                (0..).take_while(|&i| *(__tmp_90).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_91 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_91,
                (0..).take_while(|&i| *(__tmp_91).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_75()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_75() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_78);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_78)).__base);
}
pub unsafe fn system_category_76() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_79);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_79)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_92: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_92,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_92,)
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_94: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_93: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_93 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_94,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_94,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_95: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_95 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_96: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_96 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_78: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_78,
                )))
            });
            __static
        }
    });
static mut category_79: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_79,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_40_class_std___cpp2rust_future_state_int_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_44_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    pointer_: *mut std___cpp2rust_future_state_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_int_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_class_std___cpp2rust_future_state_int_(
        mut p: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_int_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_int__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_int__>::zero_init(),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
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
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_this_44_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_int_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_43_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_97: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_97,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                            &raw mut __tmp_97,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_98: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_98,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                            &raw mut __tmp_98,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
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
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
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
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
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
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_int_,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_int__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_int__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
pub unsafe fn make_shared_80(__return: *mut std_shared_ptr_std___cpp2rust_future_state_int__) {
    let mut p: *mut std___cpp2rust_future_state_int_ = {
        let __p: *mut std___cpp2rust_future_state_int_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_int_>::zero_init()));
        std___cpp2rust_future_state_int_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_81(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
    return !(std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_local_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_last_spec {
    __empty: EmptyObject,
}
pub static mut last_82: libcc2rs::LazyStatic<std_chrono_last_spec> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_chrono_last_spec>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_day {
    value_: u8,
}
impl std_chrono_day {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write(value as u8);
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_day;
        return (*this).value_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_day;
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (31));
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_100: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_99: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_99,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_99,
                        LvalueRef::bind(temporary!(__tmp_100 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_99),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        return LvalueRef::bind({
            temporary!(__tmp_102: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_101: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_101,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_101,
                        LvalueRef::bind(temporary!(__tmp_102 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_101),
                )
            })
            .as_ptr() as *mut std_chrono_day))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_104: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_103: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_103,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_103,
                        LvalueRef::bind(temporary!(__tmp_104 = 1))
                    )
                );
                std_chrono_day::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_103),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_day {
        let this = this.as_ptr() as *mut std_chrono_day;
        let mut old: std_chrono_day = *this;
        {
            temporary!(__tmp_106: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_105: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_105,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_105,
                        LvalueRef::bind(temporary!(__tmp_106 = 1))
                    )
                );
                std_chrono_day::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_105),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_day::__add(
            (*this).value_ as u32,
            std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(&raw const (*n))),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_day> {
        let this = this.as_ptr() as *mut std_chrono_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_day::__add(
            (*this).value_ as u32,
            -std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &raw const (*n),
            )),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_day;
        let other = other.as_ptr() as *const std_chrono_day;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_day;
        let other = other.as_ptr() as *const std_chrono_day;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        return ((value as i64) + (n)) as u8;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_month {
    value_: u8,
}
impl std_chrono_month {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write(value as u8);
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_month;
        return (*this).value_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_month;
        return (((*this).value_ as i32) >= (1)) && (((*this).value_ as i32) <= (12));
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        return LvalueRef::bind({
            temporary!(__tmp_108: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_107: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_107,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_107,
                        LvalueRef::bind(temporary!(__tmp_108 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_107),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_dec_6(this: LvalueRef<Self>) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        return LvalueRef::bind({
            temporary!(__tmp_110: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_109: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_109,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_109,
                        LvalueRef::bind(temporary!(__tmp_110 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_109),
                )
            })
            .as_ptr() as *mut std_chrono_month))
        });
    }
    pub unsafe fn operator_post_inc_7(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_112: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_111: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_111,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_111,
                        LvalueRef::bind(temporary!(__tmp_112 = 1))
                    )
                );
                std_chrono_month::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_111),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_8(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_month {
        let this = this.as_ptr() as *mut std_chrono_month;
        let mut old: std_chrono_month = *this;
        {
            temporary!(__tmp_114: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_113: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_113,
                    std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_1(
                        &raw mut __tmp_113,
                        LvalueRef::bind(temporary!(__tmp_114 = 1))
                    )
                );
                std_chrono_month::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_113),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this).value_ = std_chrono_month::__add(
            (*this).value_ as u32,
            std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            )),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_month> {
        let this = this.as_ptr() as *mut std_chrono_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this).value_ = std_chrono_month::__add(
            (*this).value_ as u32,
            -((std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            ))) % (12_i64)),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_month;
        let other = other.as_ptr() as *const std_chrono_month;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_month;
        let other = other.as_ptr() as *const std_chrono_month;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
    unsafe fn __add(mut value: u32, mut n: i64) -> u8 {
        let mut month: i64 = (((value as i64) + ((n) % (12_i64))) - (1_i64)) % (12_i64);
        return ((if (month) < (0_i64) {
            (month) + (12_i64)
        } else {
            month
        }) + (1_i64)) as u8;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year {
    value_: i16,
}
impl std_chrono_year {
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value_).write(value as i16);
    }
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_chrono_year;
        return (*this).value_ as i32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
        return ((*this).value_ as i32) != (-32768_i32);
    }
    pub unsafe fn operator_pos(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year;
        return *this;
    }
    pub unsafe fn operator_neg(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year;
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, -((*this).value_ as i32));
            __v
        };
    }
    pub unsafe fn is_leap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
        return ((((*this).value_ as i32) % (4)) == (0))
            && (((((*this).value_ as i32) % (100)) != (0))
                || ((((*this).value_ as i32) % (400)) == (0)));
    }
    pub unsafe fn min() -> std_chrono_year {
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, -32767_i32);
            __v
        };
    }
    pub unsafe fn max() -> std_chrono_year {
        return {
            let mut __v: std_chrono_year = ZeroInitialization::zero_init();
            std_chrono_year::constructor_2(&raw mut __v, 32767);
            __v
        };
    }
    pub unsafe fn operator_inc_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        return LvalueRef::bind({
            temporary!(__tmp_116: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_115: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_115,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_115,
                        LvalueRef::bind(temporary!(__tmp_116 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_115),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_dec_11(this: LvalueRef<Self>) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        return LvalueRef::bind({
            temporary!(__tmp_118: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_117: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_117,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_117,
                        LvalueRef::bind(temporary!(__tmp_118 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_117),
                )
            })
            .as_ptr() as *mut std_chrono_year))
        });
    }
    pub unsafe fn operator_post_inc_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_120: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_119: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_119,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_119,
                        LvalueRef::bind(temporary!(__tmp_120 = 1))
                    )
                );
                std_chrono_year::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_119),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_13(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_year {
        let this = this.as_ptr() as *mut std_chrono_year;
        let mut old: std_chrono_year = *this;
        {
            temporary!(__tmp_122: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_121: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_121,
                    std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_1(
                        &raw mut __tmp_121,
                        LvalueRef::bind(temporary!(__tmp_122 = 1))
                    )
                );
                std_chrono_year::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_121),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this).value_ = (((*this).value_ as i64)
            + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year> {
        let this = this.as_ptr() as *mut std_chrono_year;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this).value_ = (((*this).value_ as i64)
            - (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))) as i16;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year;
        let other = other.as_ptr() as *const std_chrono_year;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_year;
        let other = other.as_ptr() as *const std_chrono_year;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value_ as i32),
            &((*other).value_ as i32),
        ));
    }
}
pub unsafe fn operator_add_83(
    a: LvalueRef<Const<std_chrono_year>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year {
    let a = a.as_ptr() as *const std_chrono_year;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        let mut __v: std_chrono_year = ZeroInitialization::zero_init();
        std_chrono_year::constructor_2(
            &raw mut __v,
            ((std_chrono_year::to_i32(LvalueRef::bind(&raw const (*a))) as i64)
                + (std_chrono_duration_long__std_ratio_31556952__1__::count(LvalueRef::bind(
                    &raw const (*n),
                )))) as i32,
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_weekday {
    value_: u8,
}
impl std_chrono_weekday {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).value_).write(if (value) == (7_u32) { 0_u32 } else { value } as u8);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        (&raw mut (*this).value_).write({ temporary!(__tmp_123: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_123 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        (&raw mut (*this).value_).write({ temporary!(__tmp_124: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());std_chrono_weekday::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_124 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) } );
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return ((*this).value_ as i32) <= (6);
    }
    pub unsafe fn c_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return (*this).value_ as u32;
    }
    pub unsafe fn iso_encoding(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return if ((*this).value_ as i32) == (0) {
            7
        } else {
            (*this).value_ as i32
        } as u32;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_weekday>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday;
        let other = other.as_ptr() as *const std_chrono_weekday;
        return ((*this).value_ as i32) == ((*other).value_ as i32);
    }
    pub unsafe fn operator_inc_9(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        return LvalueRef::bind({
            temporary!(__tmp_126: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_125: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_125,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_125,
                        LvalueRef::bind(temporary!(__tmp_126 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_125),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_dec_10(this: LvalueRef<Self>) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        return LvalueRef::bind({
            temporary!(__tmp_128: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_127: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_127,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_127,
                        LvalueRef::bind(temporary!(__tmp_128 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_127),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    pub unsafe fn operator_post_inc_11(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_130: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_129: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_129,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_129,
                        LvalueRef::bind(temporary!(__tmp_130 = 1))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_129),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_post_dec_12(this: LvalueRef<Self>, mut _a0: i32) -> std_chrono_weekday {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let mut old: std_chrono_weekday = *this;
        {
            temporary!(__tmp_132: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_131: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_131,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_131,
                        LvalueRef::bind(temporary!(__tmp_132 = 1))
                    )
                );
                std_chrono_weekday::operator_sub_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_131),
                )
            }
        };
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).value_ = std_chrono_weekday::__of(
            (((*this).value_ as i64) - (4_i64))
                + ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                    &raw const (*n),
                ))) % (7_i64)),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_weekday> {
        let this = this.as_ptr() as *mut std_chrono_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        return LvalueRef::bind({
            temporary!(__tmp_134: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_133: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            &mut (*(({
                temporary!(
                    __tmp_133,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                        &raw mut __tmp_133,
                        LvalueRef::bind(temporary!(
                            __tmp_134 = -((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*n)),
                            )) % (7_i64))
                        ))
                    )
                );
                std_chrono_weekday::operator_add_assign(
                    LvalueRef::bind(&raw mut (*this)),
                    LvalueRef::bind(&mut __tmp_133),
                )
            })
            .as_ptr() as *mut std_chrono_weekday))
        });
    }
    unsafe fn __of(mut n: i64) -> u8 {
        let day: i64 = ((n) + (4_i64)) % (7_i64);
        return if (day) < (0_i64) {
            (day) + (7_i64)
        } else {
            day
        } as u8;
    }
}
pub unsafe fn operator_sub_84(
    a: LvalueRef<Const<std_chrono_weekday>>,
    b: LvalueRef<Const<std_chrono_weekday>>,
) -> std_chrono_duration_long__std_ratio_86400__1__ {
    let a = a.as_ptr() as *const std_chrono_weekday;
    let b = b.as_ptr() as *const std_chrono_weekday;
    return {
        temporary!(__tmp_135: u32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_86400__1__::constructor_3_3(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_135 =
                        (((std_chrono_weekday::c_encoding(LvalueRef::bind(&raw const (*a)),))
                            .wrapping_add(7_u32))
                        .wrapping_sub(std_chrono_weekday::c_encoding(LvalueRef::bind(
                            &raw const (*b)
                        ),)))
                        .wrapping_rem(7_u32)
                )),
            );
            __v
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_weekday_indexed {
    weekday_: std_chrono_weekday,
    index_: u8,
}
impl std_chrono_weekday_indexed {
    pub unsafe fn constructor_2(
        this: *mut Self,
        day: LvalueRef<Const<std_chrono_weekday>>,
        mut index: u32,
    ) {
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).weekday_).write(*day);
        (&raw mut (*this).index_).write(index as u8);
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (*this).weekday_;
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (*this).index_ as u32;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        return (std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_)))
            && (((*this).index_ as i32) >= (1))
            && (((*this).index_ as i32) <= (5));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_indexed;
        let _a0 = _a0.as_ptr() as *const std_chrono_weekday_indexed;
        return ({
            let _other: *const std_chrono_weekday = &(*_a0).weekday_;
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_other),
            )
        }) && (((*this).index_ as i32) == ((*_a0).index_ as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_weekday_last {
    weekday_: std_chrono_weekday,
}
impl std_chrono_weekday_last {
    pub unsafe fn constructor_1(this: *mut Self, day: LvalueRef<Const<std_chrono_weekday>>) {
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        return (*this).weekday_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        return std_chrono_weekday::ok(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_weekday_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_weekday_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_weekday_last;
        return {
            let _other: *const std_chrono_weekday = &(*_a0).weekday_;
            std_chrono_weekday::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_other),
            )
        };
    }
}
impl std_chrono_weekday {
    pub unsafe fn operator_index_15(
        this: LvalueRef<Const<Self>>,
        mut index: u32,
    ) -> std_chrono_weekday_indexed {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return {
            let mut __v: std_chrono_weekday_indexed = ZeroInitialization::zero_init();
            std_chrono_weekday_indexed::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&(*this)),
                index,
            );
            __v
        };
    }
}
impl std_chrono_weekday {
    pub unsafe fn operator_index_16(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_chrono_last_spec,
    ) -> std_chrono_weekday_last {
        let this = this.as_ptr() as *const std_chrono_weekday;
        return {
            let mut __v: std_chrono_weekday_last = ZeroInitialization::zero_init();
            std_chrono_weekday_last::constructor_1(&raw mut __v, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_month_day_last {
    month_: std_chrono_month,
}
impl std_chrono_month_day_last {
    pub unsafe fn constructor_1(this: *mut Self, m: LvalueRef<Const<std_chrono_month>>) {
        let m = m.as_ptr() as *const std_chrono_month;
        (&raw mut (*this).month_).write(*m);
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        return std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_month_day_last;
        return {
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_month_day_last;
        let other = other.as_ptr() as *const std_chrono_month_day_last;
        return {
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_cmp(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month {
    year_: std_chrono_year,
    month_: std_chrono_month,
}
impl std_chrono_year_month {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (*this).month_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month;
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_year_month;
        let other = other.as_ptr() as *const std_chrono_year_month;
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            }
        } else {
            {
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
pub unsafe fn operator_add_85(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: i64 = {
        temporary!(__tmp_136: std_chrono_month = ZeroInitialization::zero_init());
        ((std_chrono_month::to_u32(LvalueRef::bind(
            &(*(temporary!(
                __tmp_136 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
            ))),
        )) as i64)
            - (1_i64))
            + (std_chrono_duration_long__std_ratio_2629746__1__::count(LvalueRef::bind(
                &raw const (*n),
            )))
    };
    let y: i64 = if (m) >= (0_i64) {
        (m) / (12_i64)
    } else {
        -(((11_i64) - (m)) / (12_i64))
    };
    return {
        temporary!(__tmp_138: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_137: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_139: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_137,
                    std_chrono_year::constructor_2(
                        &raw mut __tmp_137,
                        ((std_chrono_year::to_i32(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_138 =
                                    std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                            )))
                        ),) as i64)
                            + (y)) as i32
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_139,
                    std_chrono_month::constructor_2(
                        &raw mut __tmp_139,
                        (((m) - ((y) * (12_i64))) + (1_i64)) as u32
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_86(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_141: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_140: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_142: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
            std_chrono_year_month::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_140 = {
                        temporary!(
                            __tmp_141 =
                                std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_83(LvalueRef::bind(&mut __tmp_141), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_142 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_87(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_144: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_143: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_143,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_143,
                    LvalueRef::bind(temporary!(
                        __tmp_144 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_85(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_143))
        }
    };
}
pub unsafe fn operator_sub_88(
    a: LvalueRef<Const<std_chrono_year_month>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_146: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_145: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month = a;
            temporary!(
                __tmp_145,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_145,
                    LvalueRef::bind(temporary!(
                        __tmp_146 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_86(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_145))
        }
    };
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_85(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_87(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_add_86(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month> {
        let this = this.as_ptr() as *mut std_chrono_year_month;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month = &(*this);
            operator_sub_88(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month_day {
    year_: std_chrono_year,
    month_: std_chrono_month,
    day_: std_chrono_day,
}
impl std_chrono_year_month_day {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        d: LvalueRef<Const<std_chrono_day>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let d = d.as_ptr() as *const std_chrono_day;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).day_).write(*d);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        this.write ( { temporary!(__tmp_148: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_147: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_147 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_148 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        this.write ( { temporary!(__tmp_150: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());temporary!(__tmp_149: std_chrono_year_month_day = ZeroInitialization::zero_init());  * (temporary!(__tmp_149 = std_chrono_year_month_day::__of ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_150 = std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * date ) ) , ) ) ) ) ) , ) , ) ) )   } ) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) {
        let date = date.as_ptr() as *const std_chrono_year_month_day_last;
        (&raw mut (*this).year_).write(std_chrono_year_month_day_last::year(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).month_).write(std_chrono_year_month_day_last::month(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).day_).write(std_chrono_year_month_day_last::day(LvalueRef::bind(
            &raw const (*date),
        )));
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).month_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (*this).day_;
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)))
            && (std_chrono_day::ok(LvalueRef::bind(&raw const (*this).day_)))
            && ((std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)))
                <= ({
                    let _y: *const std_chrono_year = &(*this).year_;
                    let _m: *const std_chrono_month = &(*this).month_;
                    std_chrono_year_month_day::__last(LvalueRef::bind(_y), LvalueRef::bind(_m))
                }));
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let m: i64 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*this).month_)) as i64;
        let y: i64 = (std_chrono_year::to_i32(LvalueRef::bind(&raw const (*this).year_)) as i64)
            - ((if (m) <= (2_i64) { 1 } else { 0 }) as i64);
        let era: i64 = (if (y) >= (0_i64) { y } else { (y) - (399_i64) }) / (400_i64);
        let of_era: i64 = (y) - ((era) * (400_i64));
        let of_year: i64 = (((((153_i64)
            * (if (m) > (2_i64) {
                (m) - (3_i64)
            } else {
                (m) + (9_i64)
            }))
            + (2_i64))
            / (5_i64))
            + (std_chrono_day::to_u32(LvalueRef::bind(&raw const (*this).day_)) as i64))
            - (1_i64);
        let n: i64 =
            ((((of_era) * (365_i64)) + ((of_era) / (4_i64))) - ((of_era) / (100_i64))) + (of_year);
        return {
            temporary!(__tmp_152: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_151: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_151, std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(&raw mut __tmp_151, LvalueRef::bind(temporary!(__tmp_152 =   (   (   ( era ) * ( 146097_i64 )   ) + ( n )   ) - ( 719468_i64 )   ) )) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        return {
            temporary!(__tmp_154: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_153: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_153 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_154 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_day;
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && (({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _other: *const std_chrono_day = &(*_a0).day_;
            std_chrono_day::operator_eq(
                LvalueRef::bind(&raw const (*this).day_),
                LvalueRef::bind(_other),
            )
        }));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_year_month_day;
        let other = other.as_ptr() as *const std_chrono_year_month_day;
        if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            return {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            };
        }
        if !({
            let _other: *const std_chrono_month = &(*other).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) {
            return {
                let _other: *const std_chrono_month = &(*other).month_;
                std_chrono_month::operator_cmp(
                    LvalueRef::bind(&raw const (*this).month_),
                    LvalueRef::bind(_other),
                )
            };
        }
        return {
            let _other: *const std_chrono_day = &(*other).day_;
            std_chrono_day::operator_cmp(
                LvalueRef::bind(&raw const (*this).day_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn __last(
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
    ) -> u32 {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let n: u32 = std_chrono_month::to_u32(LvalueRef::bind(&raw const (*m)));
        if (n) == (2_u32) {
            return if std_chrono_year::is_leap(LvalueRef::bind(&raw const (*y))) {
                29
            } else {
                28
            } as u32;
        }
        return if ((n) == (4_u32)) || ((n) == (6_u32)) || ((n) == (9_u32)) || ((n) == (11_u32)) {
            30
        } else {
            31
        } as u32;
    }
    unsafe fn __of(mut n: i64) -> std_chrono_year_month_day {
        n += 719468_i64;
        let era: i64 = (if (n) >= (0_i64) {
            n
        } else {
            (n) - (146096_i64)
        }) / (146097_i64);
        let of_era: i64 = (n) - ((era) * (146097_i64));
        let y: i64 = ((((of_era) - ((of_era) / (1460_i64))) + ((of_era) / (36524_i64)))
            - ((of_era) / (146096_i64)))
            / (365_i64);
        let of_year: i64 = (of_era) - ((((365_i64) * (y)) + ((y) / (4_i64))) - ((y) / (100_i64)));
        let m: i64 = (((5_i64) * (of_year)) + (2_i64)) / (153_i64);
        let d: i64 = ((of_year) - ((((153_i64) * (m)) + (2_i64)) / (5_i64))) + (1_i64);
        return {
            temporary!(__tmp_155: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_156: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_157: std_chrono_day = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
                std_chrono_year_month_day::constructor_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_155,
                        std_chrono_year::constructor_2(
                            &raw mut __tmp_155,
                            (((y) + ((era) * (400_i64)))
                                + ((if (m) >= (10_i64) { 1 } else { 0 }) as i64))
                                as i32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_156,
                        std_chrono_month::constructor_2(
                            &raw mut __tmp_156,
                            if (m) < (10_i64) {
                                (m) + (3_i64)
                            } else {
                                (m) - (9_i64)
                            } as u32
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_157,
                        std_chrono_day::constructor_2(&raw mut __tmp_157, d as u32)
                    )),
                );
                __v
            }
        };
    }
}
pub unsafe fn operator_add_89(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_159: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_160: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_158: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_158,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_158,
                    LvalueRef::bind(temporary!(
                        __tmp_159 =
                            std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_160 =
                            std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_85(LvalueRef::bind(&mut __tmp_158), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_161: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_163: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_161 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_162 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_163 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_90(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_165: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_164: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_166: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_167: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_164 = {
                        temporary!(
                            __tmp_165 =
                                std_chrono_year_month_day::year(LvalueRef::bind(&raw const (*a)),)
                        );
                        operator_add_83(LvalueRef::bind(&mut __tmp_165), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_166 = std_chrono_year_month_day::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_167 = std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*a)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_91(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_169: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_168: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_168,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_168,
                    LvalueRef::bind(temporary!(
                        __tmp_169 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_89(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_168))
        }
    };
}
pub unsafe fn operator_sub_92(
    a: LvalueRef<Const<std_chrono_year_month_day>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month_day;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_171: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_170: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day = a;
            temporary!(
                __tmp_170,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_170,
                    LvalueRef::bind(temporary!(
                        __tmp_171 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_90(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_170))
        }
    };
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_89(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_91(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_add_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_add_90(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day {
    pub unsafe fn operator_sub_assign_9(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day = &(*this);
            operator_sub_92(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_year_month_day_last {
    year_: std_chrono_year,
    last_: std_chrono_month_day_last,
}
impl std_chrono_year_month_day_last {
    pub unsafe fn constructor_1(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        last: LvalueRef<Const<std_chrono_month_day_last>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let last = last.as_ptr() as *const std_chrono_month_day_last;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).last_).write(*last);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return std_chrono_month_day_last::month(LvalueRef::bind(&raw const (*this).last_));
    }
    pub unsafe fn month_day_last(this: LvalueRef<Const<Self>>) -> std_chrono_month_day_last {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (*this).last_;
    }
    pub unsafe fn day(this: LvalueRef<Const<Self>>) -> std_chrono_day {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_172: std_chrono_month = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_day = ZeroInitialization::zero_init();
                std_chrono_day::constructor_2(&raw mut __v, {
                    let _y: *const std_chrono_year = &(*this).year_;
                    temporary!(
                        __tmp_172 = std_chrono_month_day_last::month(LvalueRef::bind(
                            &raw const (*this).last_
                        ),)
                    );
                    std_chrono_year_month_day::__last(
                        LvalueRef::bind(_y),
                        LvalueRef::bind(&mut __tmp_172),
                    )
                });
                __v
            }
        };
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_174: std_chrono_month = ZeroInitialization::zero_init());
            temporary!(__tmp_175: std_chrono_day = ZeroInitialization::zero_init());
            temporary!(__tmp_173: std_chrono_year_month_day = ZeroInitialization::zero_init());
            std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_173, std_chrono_year_month_day::constructor_2(&raw mut __tmp_173, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_174 = std_chrono_month_day_last::month ( LvalueRef::bind(&raw const ( * this ) . last_ ) , ) ) ), LvalueRef::bind(temporary!(__tmp_175 = std_chrono_year_month_day_last::day ( LvalueRef::bind(this ) , ) ) )) ) ) ) ) , )
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return {
            temporary!(__tmp_177: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_176: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_176 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_177 = std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month_day_last::ok(LvalueRef::bind(&raw const (*this).last_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_day_last;
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _arg0: *const std_chrono_month_day_last = &(*_a0).last_;
            std_chrono_month_day_last::operator_eq(
                LvalueRef::bind(&raw const (*this).last_),
                LvalueRef::bind(_arg0),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_chrono_year_month_day_last>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_chrono_year_month_day_last;
        let other = other.as_ptr() as *const std_chrono_year_month_day_last;
        return if !({
            let _other: *const std_chrono_year = &(*other).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) {
            {
                let _other: *const std_chrono_year = &(*other).year_;
                std_chrono_year::operator_cmp(
                    LvalueRef::bind(&raw const (*this).year_),
                    LvalueRef::bind(_other),
                )
            }
        } else {
            {
                let _other: *const std_chrono_month_day_last = &(*other).last_;
                std_chrono_month_day_last::operator_cmp(
                    LvalueRef::bind(&raw const (*this).last_),
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_year_month_weekday {
    year_: std_chrono_year,
    month_: std_chrono_month,
    weekday_: std_chrono_weekday_indexed,
}
impl std_chrono_year_month_weekday {
    pub unsafe fn constructor_2(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_indexed>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let day = day.as_ptr() as *const std_chrono_weekday_indexed;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  ;
        {
            temporary!(__tmp_178: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_179: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_178,
                    std_chrono_year_month_day::constructor_3(
                        &raw mut __tmp_178,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_179,
                    std_chrono_weekday::constructor_3(&raw mut __tmp_179, LvalueRef::bind(date))
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___ >>,
    ) {
        let date =  date.as_ptr() as *const std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  ;
        {
            temporary!(__tmp_180: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_181: std_chrono_weekday = ZeroInitialization::zero_init());
            std_chrono_year_month_weekday::constructor_5(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_180,
                    std_chrono_year_month_day::constructor_4(
                        &raw mut __tmp_180,
                        LvalueRef::bind(date)
                    )
                )),
                LvalueRef::bind(temporary!(
                    __tmp_181,
                    std_chrono_weekday::constructor_4(&raw mut __tmp_181, LvalueRef::bind(date))
                )),
            )
        };
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).month_;
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return std_chrono_weekday_indexed::weekday(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return std_chrono_weekday_indexed::index(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn weekday_indexed(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_indexed {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return (*this).weekday_;
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_183: std_chrono_day = ZeroInitialization::zero_init());temporary!(__tmp_182: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_182, std_chrono_year_month_day::constructor_2(&raw mut __tmp_182, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(& ( * this ) . month_ ), LvalueRef::bind(temporary!(__tmp_183, std_chrono_day::constructor_2(&raw mut __tmp_183, 1_u32 ) ) )) ) ) ) ) , ) } ;
        return {
            temporary!(__tmp_186: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_187: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_185: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_184: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_189: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_188: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_184 = {
                        let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & first ;
                        temporary!(
                            __tmp_185 = {
                                temporary!(
                                    __tmp_186 = std_chrono_year_month_weekday::weekday(
                                        LvalueRef::bind(this),
                                    )
                                );
                                temporary!(
                                    __tmp_187,
                                    std_chrono_weekday::constructor_3(
                                        &raw mut __tmp_187,
                                        LvalueRef::bind(&first)
                                    )
                                );
                                operator_sub_84(
                                    LvalueRef::bind(&mut __tmp_186),
                                    LvalueRef::bind(&mut __tmp_187),
                                )
                            }
                        );
                        operator_add_51(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_185))
                    }
                );
                temporary!(
                    __tmp_188,
                    std_chrono_duration_long__std_ratio_86400__1__::constructor_3_1(
                        &raw mut __tmp_188,
                        LvalueRef::bind(temporary!(
                            __tmp_189 =
                                ((std_chrono_year_month_weekday::index(LvalueRef::bind(this),)
                                    as i32)
                                    - (1))
                                    * (7)
                        ))
                    )
                );
                operator_add_51(
                    LvalueRef::bind(&mut __tmp_184),
                    LvalueRef::bind(&mut __tmp_188),
                )
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____15(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        return {
            temporary!(__tmp_191: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_190: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_190 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_191 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        if (!(std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_))))
            || (!(std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_))))
            || (!(std_chrono_weekday_indexed::ok(LvalueRef::bind(&raw const (*this).weekday_))))
        {
            return false;
        }
        return {
            temporary!(__tmp_194: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_193: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_192: std_chrono_month = ZeroInitialization::zero_init());
            ((std_chrono_year_month_weekday::index(LvalueRef::bind(this))) < (5_u32))
                || ({
                    let __object = & ( * (temporary!(__tmp_192 = std_chrono_year_month_day::month ( LvalueRef::bind(& ( * (temporary!(__tmp_193, std_chrono_year_month_day::constructor_3(&raw mut __tmp_193, LvalueRef::bind(temporary!(__tmp_194 = std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) )) ) ) ) ) , ) ) ) ) ;
                    let _other: *const std_chrono_month = &(*this).month_;
                    std_chrono_month::operator_eq(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(_other),
                    )
                })
        };
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_weekday;
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && (({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _arg0: *const std_chrono_weekday_indexed = &(*_a0).weekday_;
            std_chrono_weekday_indexed::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_arg0),
            )
        }));
    }
    unsafe fn constructor_5(
        this: *mut Self,
        date: LvalueRef<Const<std_chrono_year_month_day>>,
        day: LvalueRef<Const<std_chrono_weekday>>,
    ) {
        let date = date.as_ptr() as *const std_chrono_year_month_day;
        let day = day.as_ptr() as *const std_chrono_weekday;
        (&raw mut (*this).year_).write(std_chrono_year_month_day::year(LvalueRef::bind(
            &raw const (*date),
        )));
        (&raw mut (*this).month_).write(std_chrono_year_month_day::month(LvalueRef::bind(
            &raw const (*date),
        )));
        {
            temporary!(__tmp_195: std_chrono_day = ZeroInitialization::zero_init());
            std_chrono_weekday_indexed::constructor_2(
                &raw mut (*this).weekday_,
                LvalueRef::bind(day),
                (((std_chrono_day::to_u32(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_195 =
                            std_chrono_year_month_day::day(LvalueRef::bind(&raw const (*date)),)
                    ))),
                )))
                .wrapping_sub(1_u32))
                .wrapping_div(7_u32))
                .wrapping_add(1_u32),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_year_month_weekday_last {
    year_: std_chrono_year,
    month_: std_chrono_month,
    weekday_: std_chrono_weekday_last,
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn constructor_1(
        this: *mut Self,
        y: LvalueRef<Const<std_chrono_year>>,
        m: LvalueRef<Const<std_chrono_month>>,
        day: LvalueRef<Const<std_chrono_weekday_last>>,
    ) {
        let y = y.as_ptr() as *const std_chrono_year;
        let m = m.as_ptr() as *const std_chrono_month;
        let day = day.as_ptr() as *const std_chrono_weekday_last;
        (&raw mut (*this).year_).write(*y);
        (&raw mut (*this).month_).write(*m);
        (&raw mut (*this).weekday_).write(*day);
    }
    pub unsafe fn year(this: LvalueRef<Const<Self>>) -> std_chrono_year {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).year_;
    }
    pub unsafe fn month(this: LvalueRef<Const<Self>>) -> std_chrono_month {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).month_;
    }
    pub unsafe fn weekday(this: LvalueRef<Const<Self>>) -> std_chrono_weekday {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return std_chrono_weekday_last::weekday(LvalueRef::bind(&raw const (*this).weekday_));
    }
    pub unsafe fn weekday_last(this: LvalueRef<Const<Self>>) -> std_chrono_weekday_last {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (*this).weekday_;
    }    pub unsafe fn to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___{
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        let last : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_197: std_chrono_month_day_last = ZeroInitialization::zero_init());temporary!(__tmp_196: std_chrono_year_month_day_last = ZeroInitialization::zero_init());std_chrono_year_month_day_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(& ( * (temporary!(__tmp_196, std_chrono_year_month_day_last::constructor_1(&raw mut __tmp_196, LvalueRef::bind(& ( * this ) . year_ ), LvalueRef::bind(temporary!(__tmp_197, std_chrono_month_day_last::constructor_1(&raw mut __tmp_197, LvalueRef::bind(& ( * this ) . month_ )) ) )) ) ) ) ) , ) } ;
        return {
            temporary!(__tmp_199: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_200: std_chrono_weekday = ZeroInitialization::zero_init());
            temporary!(__tmp_198: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let _t: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & last ;
                temporary!(
                    __tmp_198 = {
                        temporary!(
                            __tmp_199,
                            std_chrono_weekday::constructor_3(
                                &raw mut __tmp_199,
                                LvalueRef::bind(&last)
                            )
                        );
                        temporary!(
                            __tmp_200 =
                                std_chrono_year_month_weekday_last::weekday(LvalueRef::bind(this),)
                        );
                        operator_sub_84(
                            LvalueRef::bind(&mut __tmp_199),
                            LvalueRef::bind(&mut __tmp_200),
                        )
                    }
                );
                operator_sub_54(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_198))
            }
        };
    }
    pub unsafe fn to_std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1____11(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___
    {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return {
            temporary!(__tmp_202: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_201: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_local_t__std_chrono_duration_long__std_ratio_86400__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_201 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_202 = std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        return (std_chrono_year::ok(LvalueRef::bind(&raw const (*this).year_)))
            && (std_chrono_month::ok(LvalueRef::bind(&raw const (*this).month_)))
            && (std_chrono_weekday_last::ok(LvalueRef::bind(&raw const (*this).weekday_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_chrono_year_month_weekday_last;
        let _a0 = _a0.as_ptr() as *const std_chrono_year_month_weekday_last;
        return ({
            let _other: *const std_chrono_year = &(*_a0).year_;
            std_chrono_year::operator_eq(
                LvalueRef::bind(&raw const (*this).year_),
                LvalueRef::bind(_other),
            )
        }) && (({
            let _other: *const std_chrono_month = &(*_a0).month_;
            std_chrono_month::operator_eq(
                LvalueRef::bind(&raw const (*this).month_),
                LvalueRef::bind(_other),
            )
        }) && ({
            let _arg0: *const std_chrono_weekday_last = &(*_a0).weekday_;
            std_chrono_weekday_last::operator_eq(
                LvalueRef::bind(&raw const (*this).weekday_),
                LvalueRef::bind(_arg0),
            )
        }));
    }
}
pub unsafe fn operator_add_93(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_204: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_205: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_203: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_203,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_203,
                    LvalueRef::bind(temporary!(
                        __tmp_204 =
                            std_chrono_year_month_day_last::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_205 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_85(LvalueRef::bind(&mut __tmp_203), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_206: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_208: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_207: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_206 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_207,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_207,
                        LvalueRef::bind(temporary!(
                            __tmp_208 =
                                std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_94(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_210: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_209: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_212: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_211: std_chrono_month_day_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day_last = ZeroInitialization::zero_init();
            std_chrono_year_month_day_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_209 = {
                        temporary!(
                            __tmp_210 = std_chrono_year_month_day_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_83(LvalueRef::bind(&mut __tmp_210), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_211,
                    std_chrono_month_day_last::constructor_1(
                        &raw mut __tmp_211,
                        LvalueRef::bind(temporary!(
                            __tmp_212 = std_chrono_year_month_day_last::month(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        ))
                    )
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_95(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_214: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_213: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_213,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_213,
                    LvalueRef::bind(temporary!(
                        __tmp_214 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_93(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_213))
        }
    };
}
pub unsafe fn operator_sub_96(
    a: LvalueRef<Const<std_chrono_year_month_day_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_day_last {
    let a = a.as_ptr() as *const std_chrono_year_month_day_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_216: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_215: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_day_last = a;
            temporary!(
                __tmp_215,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_215,
                    LvalueRef::bind(temporary!(
                        __tmp_216 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_94(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_215))
        }
    };
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_93(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_95(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_add_94(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_day_last {
    pub unsafe fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_day_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_day_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_day_last = &(*this);
            operator_sub_96(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_97(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_218: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_219: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_217: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_217,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_217,
                    LvalueRef::bind(temporary!(
                        __tmp_218 =
                            std_chrono_year_month_weekday::year(LvalueRef::bind(&raw const (*a)),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_219 =
                            std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                    ))
                )
            );
            operator_add_85(LvalueRef::bind(&mut __tmp_217), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_220: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_221: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_222: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_220 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_221 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_222 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_98(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_224: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_223: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_225: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_226: std_chrono_weekday_indexed = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_223 = {
                        temporary!(
                            __tmp_224 = std_chrono_year_month_weekday::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_83(LvalueRef::bind(&mut __tmp_224), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_225 =
                        std_chrono_year_month_weekday::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_226 = std_chrono_year_month_weekday::weekday_indexed(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_99(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_228: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_227: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_227,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_227,
                    LvalueRef::bind(temporary!(
                        __tmp_228 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_97(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_227))
        }
    };
}
pub unsafe fn operator_sub_100(
    a: LvalueRef<Const<std_chrono_year_month_weekday>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_230: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_229: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday = a;
            temporary!(
                __tmp_229,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_229,
                    LvalueRef::bind(temporary!(
                        __tmp_230 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_98(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_229))
        }
    };
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_add_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_add_97(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_sub_assign_6(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_sub_99(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_add_assign_7(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_add_98(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday {
    pub unsafe fn operator_sub_assign_8(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday = &(*this);
            operator_sub_100(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_101(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    let m: std_chrono_year_month = {
        temporary!(__tmp_232: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_233: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_231: std_chrono_year_month = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_231,
                std_chrono_year_month::constructor_2(
                    &raw mut __tmp_231,
                    LvalueRef::bind(temporary!(
                        __tmp_232 = std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_233 = std_chrono_year_month_weekday_last::month(LvalueRef::bind(
                            &raw const (*a)
                        ),)
                    ))
                )
            );
            operator_add_85(LvalueRef::bind(&mut __tmp_231), LvalueRef::bind(n))
        }
    };
    return {
        temporary!(__tmp_234: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_235: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_236: std_chrono_weekday_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_234 = std_chrono_year_month::year(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_235 = std_chrono_year_month::month(LvalueRef::bind(&raw const m),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_236 = std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_add_102(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_238: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_237: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_239: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_240: std_chrono_weekday_last = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_237 = {
                        temporary!(
                            __tmp_238 = std_chrono_year_month_weekday_last::year(LvalueRef::bind(
                                &raw const (*a)
                            ),)
                        );
                        operator_add_83(LvalueRef::bind(&mut __tmp_238), LvalueRef::bind(n))
                    }
                )),
                LvalueRef::bind(temporary!(
                    __tmp_239 = std_chrono_year_month_weekday_last::month(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_240 = std_chrono_year_month_weekday_last::weekday_last(LvalueRef::bind(
                        &raw const (*a)
                    ),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_103(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
    return {
        temporary!(__tmp_242: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_241: std_chrono_duration_long__std_ratio_2629746__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday_last = a;
            temporary!(
                __tmp_241,
                std_chrono_duration_long__std_ratio_2629746__1__::constructor_3_2(
                    &raw mut __tmp_241,
                    LvalueRef::bind(temporary!(
                        __tmp_242 = -std_chrono_duration_long__std_ratio_2629746__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_101(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_241))
        }
    };
}
pub unsafe fn operator_sub_104(
    a: LvalueRef<Const<std_chrono_year_month_weekday_last>>,
    n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month_weekday_last;
    let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
    return {
        temporary!(__tmp_244: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_243: std_chrono_duration_long__std_ratio_31556952__1__ = ZeroInitialization::zero_init());
        {
            let _a: *const std_chrono_year_month_weekday_last = a;
            temporary!(
                __tmp_243,
                std_chrono_duration_long__std_ratio_31556952__1__::constructor_3_2(
                    &raw mut __tmp_243,
                    LvalueRef::bind(temporary!(
                        __tmp_244 = -std_chrono_duration_long__std_ratio_31556952__1__::count(
                            LvalueRef::bind(&raw const (*n)),
                        )
                    ))
                )
            );
            operator_add_102(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_243))
        }
    };
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_add_assign_2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_add_101(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_sub_assign_3(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_2629746__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_2629746__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_sub_103(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_add_assign_4(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_add_102(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_chrono_year_month_weekday_last {
    pub unsafe fn operator_sub_assign_5(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<std_chrono_duration_long__std_ratio_31556952__1__>>,
    ) -> LvalueRef<std_chrono_year_month_weekday_last> {
        let this = this.as_ptr() as *mut std_chrono_year_month_weekday_last;
        let n = n.as_ptr() as *const std_chrono_duration_long__std_ratio_31556952__1__;
        (*this) = {
            let _a: *const std_chrono_year_month_weekday_last = &(*this);
            operator_sub_104(LvalueRef::bind(_a), LvalueRef::bind(n))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_div_105(
    a: LvalueRef<Const<std_chrono_year>>,
    b: LvalueRef<Const<std_chrono_month>>,
) -> std_chrono_year_month {
    let a = a.as_ptr() as *const std_chrono_year;
    let b = b.as_ptr() as *const std_chrono_month;
    return {
        let mut __v: std_chrono_year_month = ZeroInitialization::zero_init();
        std_chrono_year_month::constructor_2(&raw mut __v, LvalueRef::bind(a), LvalueRef::bind(b));
        __v
    };
}
pub unsafe fn operator_div_106(
    a: LvalueRef<Const<std_chrono_year_month>>,
    mut b: i32,
) -> std_chrono_year_month_day {
    let a = a.as_ptr() as *const std_chrono_year_month;
    return {
        temporary!(__tmp_245: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_246: std_chrono_month = ZeroInitialization::zero_init());
        temporary!(__tmp_247: std_chrono_day = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_day = ZeroInitialization::zero_init();
            std_chrono_year_month_day::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_245 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_246 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_247,
                    std_chrono_day::constructor_2(&raw mut __tmp_247, b as u32)
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_107(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_indexed>>,
) -> std_chrono_year_month_weekday {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let b = b.as_ptr() as *const std_chrono_weekday_indexed;
    return {
        temporary!(__tmp_248: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_249: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday::constructor_2(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_248 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_249 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(b),
            );
            __v
        }
    };
}
pub unsafe fn operator_div_108(
    a: LvalueRef<Const<std_chrono_year_month>>,
    b: LvalueRef<Const<std_chrono_weekday_last>>,
) -> std_chrono_year_month_weekday_last {
    let a = a.as_ptr() as *const std_chrono_year_month;
    let b = b.as_ptr() as *const std_chrono_weekday_last;
    return {
        temporary!(__tmp_250: std_chrono_year = ZeroInitialization::zero_init());
        temporary!(__tmp_251: std_chrono_month = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init();
            std_chrono_year_month_weekday_last::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_250 = std_chrono_year_month::year(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_251 = std_chrono_year_month::month(LvalueRef::bind(&raw const (*a)),)
                )),
                LvalueRef::bind(b),
            );
            __v
        }
    };
}
pub static mut January_109: libcc2rs::LazyStatic<std_chrono_month> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: std_chrono_month = ZeroInitialization::zero_init();
            std_chrono_month::constructor_2(&raw mut __v, 1_u32);
            __v
        }
    });
pub unsafe fn operator_eq_110(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b = b.as_ptr() as *const std_chrono_leap_second;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        let _b: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * b ) . date_ ;
        operator_eq_58(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_cmp_111(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_leap_second>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b = b.as_ptr() as *const std_chrono_leap_second;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        let _b: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * b ) . date_ ;
        operator_cmp_59(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_cmp_112(
    a: LvalueRef<Const<std_chrono_leap_second>>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_leap_second;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = & ( * a ) . date_ ;
        operator_cmp_60(LvalueRef::bind(_a), LvalueRef::bind(b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_leap_second {
    date_:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    value_: std_chrono_duration_long__std_ratio_1__1__,
}
impl std_chrono_leap_second {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut date: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
        mut value: std_chrono_duration_long__std_ratio_1__1__,
    ) {
        (&raw mut (*this).date_).write(date);
        (&raw mut (*this).value_).write(value);
    }
    pub unsafe fn date(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___
    {
        let this = this.as_ptr() as *const std_chrono_leap_second;
        return (*this).date_;
    }
    pub unsafe fn value(
        this: LvalueRef<Const<Self>>,
    ) -> std_chrono_duration_long__std_ratio_1__1__ {
        let this = this.as_ptr() as *const std_chrono_leap_second;
        return (*this).value_;
    }
}
pub unsafe fn __cpp2rust_check_thread_113(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_75()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
}
pub unsafe fn __cpp2rust_system_time_114(
    time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> ::libc::timespec {
    let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let left: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_253: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_252: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_252 = {
                    let _a: *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = time ;
                    temporary!(__tmp_253 = std_chrono_steady_clock::now());
                    operator_sub_57(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_253))
                }
            );
            duration_cast_33(LvalueRef::bind(&mut __tmp_252))
        }
    };
    let mut ns: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_255: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_254: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_254 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_255 = std_chrono_system_clock::now ( ) ) ) ) ) , ) );
            duration_cast_33(LvalueRef::bind(&mut __tmp_254))
        }
    };
    if {
        temporary!(__tmp_256: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::is_gt({
            let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__ = &left;
            temporary!(__tmp_256 = std_chrono_duration_long__std_ratio_1__1000000000__::zero());
            operator_cmp_44(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_256))
        })
    } {
        std_chrono_duration_long__std_ratio_1__1000000000__::operator_add_assign(
            LvalueRef::bind(&raw mut ns),
            LvalueRef::bind(&left),
        );
    }
    let mut result: ::libc::timespec = std::mem::zeroed();
    result.tv_sec = ((std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) / (1000000000_i64)) as ::libc::time_t;
    result.tv_nsec = (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
        &raw const ns,
    ))) % (1000000000_i64);
    return result;
}pub unsafe fn __cpp2rust_deadline_115 ( time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__ >>, ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_257: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_258: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_257 = std_chrono_steady_clock::now());
            temporary!(__tmp_258 = ceil_48(LvalueRef::bind(time),));
            operator_add_53(
                LvalueRef::bind(&mut __tmp_257),
                LvalueRef::bind(&mut __tmp_258),
            )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_defer_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        __cpp2rust_check_thread_113(libc::pthread_mutex_lock(
            &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t,
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_mutex;
        return (libc::pthread_mutex_trylock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t))
            == (0);
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_unlock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = this.as_ptr() as *mut std_mutex;
        return &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t;
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_destroy(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_mutex_ {
    mutex_: *mut std_mutex,
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if !((*this).owns_) {
            __cpp2rust_check_thread_113(libc::EPERM);
        }
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = false;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_113(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_113(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_sys_info {
    pub begin:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    pub end:
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___,
    pub offset: std_chrono_duration_long__std_ratio_1__1__,
    pub save: std_chrono_duration_long__std_ratio_60__1__,
    pub abbrev: Vec<libc::c_char>,
}
impl std_chrono_sys_info {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_sys_info>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_sys_info;
        (&raw mut (*this).begin).write((*_a0).begin);
        (&raw mut (*this).end).write((*_a0).end);
        (&raw mut (*this).offset).write((*_a0).offset);
        (&raw mut (*this).save).write((*_a0).save);
        (&raw mut (*this).abbrev).write(std::mem::replace(&mut (*_a0).abbrev, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(&raw mut (*this).begin) ;
        std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_1(&raw mut (*this).end) ;
        (&raw mut (*this).offset).write(<std_chrono_duration_long__std_ratio_1__1__>::default());
        (&raw mut (*this).save).write(<std_chrono_duration_long__std_ratio_60__1__>::default());
        (&raw mut (*this).abbrev).write(vec![0]);
    }
}
pub static mut unique_116: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub static mut nonexistent_117: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 1 });
pub static mut ambiguous_118: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_local_info {
    pub result: i32,
    pub first: std_chrono_sys_info,
    pub second: std_chrono_sys_info,
}
impl std_chrono_local_info {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).result).write(0_i32);
        std_chrono_sys_info::constructor_1(&raw mut (*this).first);
        std_chrono_sys_info::constructor_1(&raw mut (*this).second);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_local_info>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_local_info;
        (&raw mut (*this).result).write((*_a0).result);
        std_chrono_sys_info::constructor_3(
            &raw mut (*this).first,
            RvalueRef::bind(&mut (*_a0).first),
        );
        std_chrono_sys_info::constructor_3(
            &raw mut (*this).second,
            RvalueRef::bind(&mut (*_a0).second),
        );
    }
}
pub type std_chrono_choose = i32;
pub const std_chrono_choose_earliest: std_chrono_choose = 0;
pub const std_chrono_choose_latest: std_chrono_choose = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_nonexistent_local_time {
    pub __base: std_runtime_error,
}
impl std_chrono_nonexistent_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_nonexistent_local_time>(
            c"NSt6chrono22nonexistent_local_timeE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_chrono_nonexistent_local_time>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_nonexistent_local_time, __base.__base)
                as *mut std_chrono_nonexistent_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_chrono_nonexistent_local_time {
    unsafe fn delete_virtual(__p: *mut std_chrono_nonexistent_local_time) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    unsafe fn destroy_virtual(this: LvalueRef<std_chrono_nonexistent_local_time>) {
        let __p = this.as_ptr() as *mut std_chrono_nonexistent_local_time;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_chrono_nonexistent_local_time {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_chrono_nonexistent_local_time>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_chrono_nonexistent_local_time;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_chrono_nonexistent_local_time>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_nonexistent_local_time;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_nonexistent_local_time::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_ambiguous_local_time {
    pub __base: std_runtime_error,
}
impl std_chrono_ambiguous_local_time {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_chrono_ambiguous_local_time>(
            c"NSt6chrono20ambiguous_local_timeE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_chrono_ambiguous_local_time>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_chrono_ambiguous_local_time, __base.__base)
                as *mut std_chrono_ambiguous_local_time;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_chrono_ambiguous_local_time {
    unsafe fn delete_virtual(__p: *mut std_chrono_ambiguous_local_time) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    unsafe fn destroy_virtual(this: LvalueRef<std_chrono_ambiguous_local_time>) {
        let __p = this.as_ptr() as *mut std_chrono_ambiguous_local_time;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_chrono_ambiguous_local_time {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_chrono_ambiguous_local_time>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_chrono_ambiguous_local_time;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_chrono_ambiguous_local_time>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_ambiguous_local_time;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_chrono_ambiguous_local_time::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono___zone_rule_change {
    pub kind: libc::c_char,
    pub month: i32,
    pub week: i32,
    pub day: i32,
    pub time: i64,
}
impl std_chrono___zone_rule_change {
    pub unsafe fn seconds_in(this: LvalueRef<Const<Self>>, mut year: i32) -> i64 {
        let this = this.as_ptr() as *const std_chrono___zone_rule_change;
        let first : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_261: std_chrono_year = ZeroInitialization::zero_init());temporary!(__tmp_260: std_chrono_year_month = ZeroInitialization::zero_init());temporary!(__tmp_259: std_chrono_year_month_day = ZeroInitialization::zero_init());std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_259 =   { temporary!(__tmp_260 =   { temporary!(__tmp_261, std_chrono_year::constructor_2(&raw mut __tmp_261, year ) ); operator_div_105 ( LvalueRef ::bind ( & mut __tmp_261 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut January_109)) ) , ) }   ); operator_div_106 ( LvalueRef ::bind ( & mut __tmp_260 ) , 1 , ) }   ) ) ) ) , ) } ;
        if ((*this).kind as i32) == (('J' as libc::c_char) as i32) {
            let passed: bool = {
                temporary!(__tmp_262: std_chrono_year = ZeroInitialization::zero_init());
                (std_chrono_year::is_leap(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_262,
                        std_chrono_year::constructor_2(&raw mut __tmp_262, year)
                    ))),
                ))) && (((*this).day) >= (60))
            };
            return (((((*this).day) - (if passed { 0 } else { 1 })) as i64) * (86400_i64))
                + ((*this).time);
        }
        if ((*this).kind as i32) == (('n' as libc::c_char) as i32) {
            return (((*this).day as i64) * (86400_i64)) + ((*this).time);
        }
        let date: std_chrono_year_month = {
            temporary!(__tmp_263: std_chrono_year = ZeroInitialization::zero_init());
            temporary!(__tmp_264: std_chrono_month = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_263,
                    std_chrono_year::constructor_2(&raw mut __tmp_263, year)
                );
                temporary!(
                    __tmp_264,
                    std_chrono_month::constructor_2(&raw mut __tmp_264, (*this).month as u32)
                );
                operator_div_105(
                    LvalueRef::bind(&mut __tmp_263),
                    LvalueRef::bind(&mut __tmp_264),
                )
            }
        };
        object!(on, std_chrono_weekday::constructor_2((*this).day as u32));
        let found : std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = { temporary!(__tmp_266: std_chrono_weekday_last = ZeroInitialization::zero_init());temporary!(__tmp_265: std_chrono_year_month_weekday_last = ZeroInitialization::zero_init());temporary!(__tmp_268: std_chrono_weekday_indexed = ZeroInitialization::zero_init());temporary!(__tmp_267: std_chrono_year_month_weekday = ZeroInitialization::zero_init());if   ( ( * this ) . week ) == ( 5 )   { std_chrono_year_month_weekday_last::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____10 ( LvalueRef::bind(& ( * (temporary!(__tmp_265 =   { let _a: *const std_chrono_year_month  = & date ; temporary!(__tmp_266 = std_chrono_weekday :: operator_index_16 ( LvalueRef::bind(&raw const on ) ,  *libcc2rs::LazyStatic::get(&raw mut last_82)  , ) ); operator_div_108 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_266 ) , ) }   ) ) ) ) , ) } else { std_chrono_year_month_weekday::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_267 =   { let _a: *const std_chrono_year_month  = & date ; temporary!(__tmp_268 = std_chrono_weekday :: operator_index_15 ( LvalueRef::bind(&raw const on ) ,   ( * this ) . week as u32   , ) ); operator_div_107 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_268 ) , ) }   ) ) ) ) , ) } } ;
        return {
            temporary!(__tmp_269: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
            ((std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_269 = {
                        let _a: *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___  = & found ;
                        operator_sub_56(LvalueRef::bind(_a), LvalueRef::bind(&first))
                    }
                ))),
            ))) * (86400_i64))
                + ((*this).time)
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_chrono___zone_rule_change {
    fn default() -> Self {
        unsafe {
            std_chrono___zone_rule_change {
                kind: ('M' as libc::c_char),
                month: 0,
                week: 0,
                day: 0,
                time: 7200_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono___zone_rule {
    pub is_valid: bool,
    pub has_summer: bool,
    pub standard_name: Vec<libc::c_char>,
    pub summer_name: Vec<libc::c_char>,
    pub standard_offset: i64,
    pub summer_offset: i64,
    pub start: std_chrono___zone_rule_change,
    pub stop: std_chrono___zone_rule_change,
    text_: Vec<libc::c_char>,
    at_: usize,
}
impl std_chrono___zone_rule {
    pub unsafe fn constructor_1(this: *mut Self, text: LvalueRef<Const<Vec<libc::c_char>>>) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).is_valid).write(false);
        (&raw mut (*this).has_summer).write(false);
        (&raw mut (*this).standard_name).write(vec![0]);
        (&raw mut (*this).summer_name).write(vec![0]);
        (&raw mut (*this).standard_offset).write(0_i64);
        (&raw mut (*this).summer_offset).write(0_i64);
        (&raw mut (*this).start).write(<std_chrono___zone_rule_change>::default());
        (&raw mut (*this).stop).write(<std_chrono___zone_rule_change>::default());
        (&raw mut (*this).text_).write((*text).clone());
        (&raw mut (*this).at_).write(0_usize);
        if ((*this).text_).len() <= 1 {
            return;
        }
        {
            temporary!(__tmp_270: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).standard_name = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_270,
                        std_chrono___zone_rule::name(LvalueRef::bind(this), &raw mut __tmp_270,)
                    ))),
                    vec![0],
                );
            }
        };
        (*this).standard_offset = -std_chrono___zone_rule::time(LvalueRef::bind(this));
        (*this).is_valid = true;
        if ((*this).at_) == (((*this).text_).len() - 1) {
            return;
        }
        {
            temporary!(__tmp_271: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).summer_name = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_271,
                        std_chrono___zone_rule::name(LvalueRef::bind(this), &raw mut __tmp_271,)
                    ))),
                    vec![0],
                );
            }
        };
        (*this).summer_offset =
            if (std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                == ((',' as libc::c_char) as i32)
            {
                ((*this).standard_offset) + (3600_i64)
            } else {
                -std_chrono___zone_rule::time(LvalueRef::bind(this))
            };
        (*this).has_summer =
            std_chrono___zone_rule::next(LvalueRef::bind(this), ',' as libc::c_char);
        if (*this).has_summer {
            (*this).start = std_chrono___zone_rule::read_change(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), ',' as libc::c_char);
            (*this).stop = std_chrono___zone_rule::read_change(LvalueRef::bind(this));
        }
    }
    pub unsafe fn info(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_chrono_sys_info,
        mut time: i64,
    ) {
        let this = this.as_ptr() as *const std_chrono___zone_rule;
        let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
        std_chrono_sys_info::constructor_1(__return);
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_272: i32 = ZeroInitialization::zero_init());
            (*info).save = {
                let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(__tmp_272 = 0)),
                );
                __v
            }
        };
        if !((*this).has_summer) {
            ( * info ) . begin = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( ) ;
            ( * info ) . end = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( ) ;
            (*info).offset = {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(&(*this).standard_offset),
                );
                __v
            };
            {
                (*info).abbrev = ((*this).standard_name).clone();
            };
            _returned_info.release();
            return;
        }
        let year: i32 = {
            temporary!(__tmp_277: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_276: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_275: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
            temporary!(__tmp_274: std_chrono_year_month_day = ZeroInitialization::zero_init());
            temporary!(__tmp_273: std_chrono_year = ZeroInitialization::zero_init());
            std_chrono_year::to_i32(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_273 = std_chrono_year_month_day::year(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_274,
                            std_chrono_year_month_day::constructor_3(
                                &raw mut __tmp_274,
                                LvalueRef::bind(temporary!(
                                    __tmp_275 = {
                                        temporary!(__tmp_276, std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __tmp_276, LvalueRef::bind(temporary!(__tmp_277, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_277, LvalueRef::bind(& time )) ) )) );
                                        floor_50(LvalueRef::bind(&mut __tmp_276))
                                    }
                                ))
                            )
                        )))
                    ),)
                ))),
            ))
        };
        let mut before: i64 = (-9223372036854775807_i64) - (1_i64);
        let mut after: i64 = 9223372036854775807_i64;
        let mut is_summer: bool = false;
        {
            let mut y: i32 = (year) - (1);
            'loop_: while (y) <= ((year) + (1)) {
                'for_body: {
                    let first: i64 = {
                        temporary!(__tmp_282: std_chrono_year = ZeroInitialization::zero_init());
                        temporary!(__tmp_281: std_chrono_year_month = ZeroInitialization::zero_init());
                        temporary!(__tmp_280: std_chrono_year_month_day = ZeroInitialization::zero_init());
                        temporary!(__tmp_279: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___ = ZeroInitialization::zero_init());
                        temporary!(__tmp_278: std_chrono_duration_long__std_ratio_86400__1__ = ZeroInitialization::zero_init());
                        ( std_chrono_duration_long__std_ratio_86400__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_278 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_279 = std_chrono_year_month_day::to_std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_86400__1____14 ( LvalueRef::bind(& ( * (temporary!(__tmp_280 =   { temporary!(__tmp_281 =   { temporary!(__tmp_282, std_chrono_year::constructor_2(&raw mut __tmp_282, y ) ); operator_div_105 ( LvalueRef ::bind ( & mut __tmp_282 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut January_109)) ) , ) }   ); operator_div_106 ( LvalueRef ::bind ( & mut __tmp_281 ) , 1 , ) }   ) ) ) ) , ) ) ) ) ) , ) ) ) ) ) , ) ) * ( 86400_i64 )
                    };
                    let starts: i64 = ((first)
                        + (std_chrono___zone_rule_change::seconds_in(
                            LvalueRef::bind(&raw const (*this).start),
                            y,
                        )))
                        - ((*this).standard_offset);
                    let stops: i64 = ((first)
                        + (std_chrono___zone_rule_change::seconds_in(
                            LvalueRef::bind(&raw const (*this).stop),
                            y,
                        )))
                        - ((*this).summer_offset);
                    let starts_later: bool = (starts) > (stops);
                    {
                        let mut i: i32 = 0;
                        'loop_: while (i) < (2) {
                            'for_body: {
                                let to_summer: bool =
                                    (((i) == (1)) as i32) == (starts_later as i32);
                                let at: i64 = if to_summer { starts } else { stops };
                                if (at) <= (time) {
                                    before = at;
                                    is_summer = to_summer;
                                } else if (at) < (after) {
                                    after = at;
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
            temporary!(__tmp_283: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).begin = {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_283, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_283, LvalueRef::bind(& before )) ) )) ;
                __v
            }
        };
        {
            temporary!(__tmp_284: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).end = {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_284, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_284, LvalueRef::bind(& after )) ) )) ;
                __v
            }
        };
        (*info).offset = {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(if is_summer {
                    &(*this).summer_offset as *const i64
                } else {
                    &(*this).standard_offset as *const i64
                }),
            );
            __v
        };
        {
            (*info).abbrev = (*if is_summer {
                &(*this).summer_name as *const Vec<libc::c_char>
            } else {
                &(*this).standard_name as *const Vec<libc::c_char>
            })
            .clone();
        };
        if is_summer {
            {
                temporary!(__tmp_286: i64 = ZeroInitialization::zero_init());
                temporary!(__tmp_285: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                (*info).save = {
                    temporary!(
                        __tmp_285,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            &raw mut __tmp_285,
                            LvalueRef::bind(temporary!(
                                __tmp_286 = ((*this).summer_offset) - ((*this).standard_offset)
                            ))
                        )
                    );
                    duration_cast_35(LvalueRef::bind(&mut __tmp_285))
                }
            };
        }
        _returned_info.release();
        return;
    }
    unsafe fn peek(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_chrono___zone_rule;
        return if ((*this).at_) < (((*this).text_).len() - 1) {
            (&(*this)).text_[(*this).at_]
        } else {
            '\0' as libc::c_char
        };
    }
    unsafe fn next(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        if (std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32) != (c as i32)
        {
            return false;
        }
        (*this).at_.prefix_inc();
        return true;
    }
    unsafe fn name(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        if std_chrono___zone_rule::next(LvalueRef::bind(this), '<' as libc::c_char) {
            'loop_: while (((*this).at_) < (((*this).text_).len() - 1))
                && (!(std_chrono___zone_rule::next(LvalueRef::bind(this), '>' as libc::c_char)))
            {
                {
                    let mut __tmp_287 = { (&mut (*this)).text_[(*this).at_.postfix_inc()] };
                    (name).append_chars(&[__tmp_287]);
                };
            }
            __return.write(std::mem::replace(&mut name, vec![0]));
            return;
        }
        'loop_: while (((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const()))
            as i32)
            >= (('a' as libc::c_char) as i32))
            && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                <= (('z' as libc::c_char) as i32)))
            || (((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                >= (('A' as libc::c_char) as i32))
                && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                    <= (('Z' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_288 = { (&mut (*this)).text_[(*this).at_.postfix_inc()] };
                (name).append_chars(&[__tmp_288]);
            };
        }
        __return.write(std::mem::replace(&mut name, vec![0]));
        return;
    }
    unsafe fn number(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut n: i32 = 0;
        'loop_: while ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
            >= (('0' as libc::c_char) as i32))
            && ((std_chrono___zone_rule::peek(LvalueRef::bind((this).cast_const())) as i32)
                <= (('9' as libc::c_char) as i32))
        {
            n = ((n) * (10))
                + (((&mut (*this)).text_[(*this).at_.postfix_inc()] as i32)
                    - (('0' as libc::c_char) as i32));
        }
        return n;
    }
    unsafe fn time(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let negative: bool =
            std_chrono___zone_rule::next(LvalueRef::bind(this), '-' as libc::c_char);
        if !(negative) {
            std_chrono___zone_rule::next(LvalueRef::bind(this), '+' as libc::c_char);
        }
        let mut seconds: i64 =
            (std_chrono___zone_rule::number(LvalueRef::bind(this)) as i64) * (3600_i64);
        if std_chrono___zone_rule::next(LvalueRef::bind(this), ':' as libc::c_char) {
            seconds += ((std_chrono___zone_rule::number(LvalueRef::bind(this))) * (60)) as i64;
            if std_chrono___zone_rule::next(LvalueRef::bind(this), ':' as libc::c_char) {
                seconds += std_chrono___zone_rule::number(LvalueRef::bind(this)) as i64;
            }
        }
        return if negative { -seconds } else { seconds };
    }
    unsafe fn read_change(this: LvalueRef<Self>) -> std_chrono___zone_rule_change {
        let this = this.as_ptr() as *mut std_chrono___zone_rule;
        let mut c: std_chrono___zone_rule_change = <std_chrono___zone_rule_change>::default();
        if std_chrono___zone_rule::next(LvalueRef::bind(this), 'M' as libc::c_char) {
            c.month = std_chrono___zone_rule::number(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), '.' as libc::c_char);
            c.week = std_chrono___zone_rule::number(LvalueRef::bind(this));
            std_chrono___zone_rule::next(LvalueRef::bind(this), '.' as libc::c_char);
            c.day = std_chrono___zone_rule::number(LvalueRef::bind(this));
        } else {
            c.kind = if std_chrono___zone_rule::next(LvalueRef::bind(this), 'J' as libc::c_char) {
                'J' as libc::c_char
            } else {
                'n' as libc::c_char
            };
            c.day = std_chrono___zone_rule::number(LvalueRef::bind(this));
        }
        if std_chrono___zone_rule::next(LvalueRef::bind(this), '/' as libc::c_char) {
            c.time = std_chrono___zone_rule::time(LvalueRef::bind(this));
        }
        return c;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_chrono___zone_rule>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono___zone_rule;
        (&raw mut (*this).is_valid).write((*_a0).is_valid);
        (&raw mut (*this).has_summer).write((*_a0).has_summer);
        (&raw mut (*this).standard_name)
            .write(std::mem::replace(&mut (*_a0).standard_name, vec![0]));
        (&raw mut (*this).summer_name).write(std::mem::replace(&mut (*_a0).summer_name, vec![0]));
        (&raw mut (*this).standard_offset).write((*_a0).standard_offset);
        (&raw mut (*this).summer_offset).write((*_a0).summer_offset);
        (&raw mut (*this).start).write((*_a0).start);
        (&raw mut (*this).stop).write((*_a0).stop);
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        (&raw mut (*this).at_).write((*_a0).at_);
    }
}
pub unsafe fn __zone_directory_119() -> *const libc::c_char {
    return c"/usr/share/zoneinfo/".as_ptr();
}
pub unsafe fn __read_file_120(
    __return: *mut Vec<libc::c_char>,
    name: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut file: *mut ::libc::FILE = libc::fopen((*name).as_ptr(), c"rb".as_ptr());
    if !(!(file).is_null()) {
        __return.write(std::mem::replace(&mut text, vec![0]));
        return;
    }
    object!(chars, CxxVector<libc::c_char>, |chars| {
        Constructor::construct(chars, (4096_usize,))
    });
    'loop_: loop {
        let mut n: usize = c_fread(
            (chars).data() as *mut ::libc::c_void,
            1_usize,
            (chars).size(),
            file,
        );
        if !(n != 0) {
            break;
        }
        {
            let mut __tmp_289 = { ((chars).data()).cast_const() };
            (text).splice((text).len().saturating_sub(1)..(text).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_289, n).to_vec();
                v.push(0);
                v
            });
        };
    }
    libc::fclose(file);
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn operator_eq_121(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_time_zone;
    let b = b.as_ptr() as *const std_chrono_time_zone;
    return (&(*a).name_) == (&(*b).name_);
}
pub unsafe fn operator_cmp_122(
    a: LvalueRef<Const<std_chrono_time_zone>>,
    b: LvalueRef<Const<std_chrono_time_zone>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_time_zone;
    let b = b.as_ptr() as *const std_chrono_time_zone;
    return StrongOrdering::from(((*a).name_).compare_chars(((*b).name_).chars()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_chrono_time_zone_period {
    pub begin: i64,
    pub offset: i64,
    pub save: i64,
    pub name: Vec<libc::c_char>,
}
impl std_chrono_time_zone_period {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone_period>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone_period;
        (&raw mut (*this).begin).write((*_a0).begin);
        (&raw mut (*this).offset).write((*_a0).offset);
        (&raw mut (*this).save).write((*_a0).save);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).begin).write(0_i64);
        (&raw mut (*this).offset).write(0_i64);
        (&raw mut (*this).save).write(0_i64);
        (&raw mut (*this).name).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_chrono_time_zone {
    name_: Vec<libc::c_char>,
    is_loaded_: bool,
    periods_: CxxVector<std_chrono_time_zone_period>,
    rule_: Vec<libc::c_char>,
}
impl std_chrono_time_zone {
    pub unsafe fn constructor_1(this: *mut Self, name: ParameterObject<Vec<libc::c_char>>) {
        let name = name.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*name), vec![0]));
        (&raw mut (*this).is_loaded_).write(false);
        Constructor::construct(&raw mut (*this).periods_, ());
        (&raw mut (*this).rule_).write(vec![0]);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*_a0).name_, vec![0]));
        (&raw mut (*this).is_loaded_).write((*_a0).is_loaded_);
        Constructor::construct(
            &raw mut (*this).periods_,
            ((&mut (*_a0).periods_).bind_rvalue(),),
        );
        (&raw mut (*this).rule_).write(std::mem::replace(&mut (*_a0).rule_, vec![0]));
    }
    pub unsafe fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        return basic_string_convert_123(LvalueRef::bind(&(*this).name_));
    }
    unsafe fn __number(
        data: LvalueRef<Const<Vec<libc::c_char>>>,
        mut at: usize,
        mut size: usize,
    ) -> i64 {
        let data = data.as_ptr() as *const Vec<libc::c_char>;
        let negative: bool = ((((&(*data))[at] as u8) as i32) & (128)) != (0);
        let mut n: u64 = if negative { !0_u64 } else { 0_u64 };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (size) {
                'for_body: {
                    n = ((n) << (8)) | (((&(*data))[(at).wrapping_add(i)] as u8) as u64);
                }
                i.prefix_inc();
            }
        }
        return n as i64;
    }
    unsafe fn __load(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        libcc2rs::LazyStatic::get(&raw mut loading_124);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(
                &mut (*libcc2rs::LazyStatic::get(&raw mut loading_124))
            ))
        );
        if (*this).is_loaded_ {
            return;
        }
        (*(&raw const (*this).is_loaded_).cast_mut()) = true;
        object!(data, Vec<libc::c_char>, |data| {
            temporary!(__tmp_290: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_290 = {
                        let mut __tmp_291 = { __zone_directory_119() };
                        let mut __s =
                            ::std::slice::from_raw_parts(__tmp_291, libc::strlen(__tmp_291))
                                .to_vec();
                        __s.extend_from_slice(&(*this).name_);
                        __s
                    }
                );
                __read_file_120(data, LvalueRef::bind(&mut __tmp_290))
            }
        });
        if {
            temporary!(__tmp_292: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (((data).len() - 1) < (44_usize))
                || (!((*temporary!(
                    __tmp_292 = {
                        let __range = (0_usize)
                            ..::std::cmp::min((0_usize).saturating_add(4_usize), (data).len() - 1);
                        let mut __tmp1 = (data)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )) == {
                    std::slice::from_raw_parts(
                        c"TZif".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"TZif".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
        } {
            {
                temporary!(__tmp_293: std_chrono_time_zone_period = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    ((&raw const (*this).periods_).cast_mut()).bind_lvalue(),
                    (temporary!(
                        __tmp_293 = std_chrono_time_zone_period {
                            begin: ((-9223372036854775807_i64) - (1_i64)),
                            offset: 0_i64,
                            save: 0_i64,
                            name: std::slice::from_raw_parts(
                                c"UTC".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"UTC".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                        }
                    ))
                    .bind_rvalue(),
                )
            };
            return;
        }
        let mut header: usize = 0_usize;
        let mut width: usize = 4_usize;
        if (data[4_usize] as i32) >= (('2' as libc::c_char) as i32) {
            header = std_chrono_time_zone::__end(LvalueRef::bind(&data), 0_usize, 4_usize);
            width = 8_usize;
        }
        let times: usize = std_chrono_time_zone::__number(
            LvalueRef::bind(&data),
            (header).wrapping_add(32_usize),
            4_usize,
        ) as usize;
        let types: usize = std_chrono_time_zone::__number(
            LvalueRef::bind(&data),
            (header).wrapping_add(36_usize),
            4_usize,
        ) as usize;
        let at: usize = (header).wrapping_add(44_usize);
        let indexes: usize = (at).wrapping_add((times).wrapping_mul(width));
        let records: usize = (indexes).wrapping_add(times);
        let names: usize = (records).wrapping_add((types).wrapping_mul(6_usize));
        let mut standard: i64 = 0_i64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) <= (times) {
                'for_body: {
                    let type_: usize = if (i) == (0_usize) {
                        0
                    } else {
                        (data[((indexes).wrapping_add(i)).wrapping_sub(1_usize)] as u8) as i32
                    } as usize;
                    let record: usize = (records).wrapping_add((type_).wrapping_mul(6_usize));
                    object!(p, std_chrono_time_zone_period::constructor_1());
                    p.begin = if (i) == (0_usize) {
                        (-9223372036854775807_i64) - (1_i64)
                    } else {
                        {
                            let _at: usize =
                                (at).wrapping_add(((i).wrapping_sub(1_usize)).wrapping_mul(width));
                            let _size: usize = width;
                            std_chrono_time_zone::__number(LvalueRef::bind(&data), _at, _size)
                        }
                    };
                    p.offset =
                        std_chrono_time_zone::__number(LvalueRef::bind(&data), record, 4_usize);
                    let is_summer: bool = (data[(record).wrapping_add(4_usize)] as i32) != (0);
                    if !(is_summer) {
                        standard = p.offset;
                    }
                    if is_summer {
                        p.save = (p.offset) - (standard);
                        {
                            let mut next: usize = i;
                            'loop_: while ((p.save) != (3600_i64)) && ((next) < (times)) {
                                'for_body: {
                                    let other: usize = (records).wrapping_add(
                                        ((data[(indexes).wrapping_add(next)] as u8) as usize)
                                            .wrapping_mul(6_usize as usize),
                                    );
                                    if (data[(other).wrapping_add(4_usize)] as i32) == (0) {
                                        let save: i64 = (p.offset)
                                            - (std_chrono_time_zone::__number(
                                                LvalueRef::bind(&data),
                                                other,
                                                4_usize,
                                            ));
                                        p.save = if ((save) == (3600_i64)) || ((p.save) <= (0_i64))
                                        {
                                            save
                                        } else {
                                            p.save
                                        };
                                        break 'loop_;
                                    }
                                }
                                next.prefix_inc();
                            }
                        }
                        p.save = if (p.save) <= (0_i64) {
                            3600_i64
                        } else {
                            p.save
                        };
                    } else {
                        p.save = 0_i64;
                    }
                    {
                        temporary!(__tmp_294: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            p.name = std::mem::replace(
                                &mut (*(temporary!(
                                    __tmp_294 = {
                                        let mut __tmp_295 = {
                                            (data).as_ptr().offset((names) as isize).offset(
                                                ((data[(record).wrapping_add(5_usize)] as u8)
                                                    as i32)
                                                    as isize,
                                            )
                                        };
                                        std::slice::from_raw_parts(
                                            __tmp_295,
                                            (0..).take_while(|&i| *(__tmp_295).add(i) != 0).count()
                                                + 1,
                                        )
                                        .to_vec()
                                    }
                                ))),
                                vec![0],
                            );
                        }
                    };
                    if ((i) > (0_usize))
                        && (((*((*this).periods_).back()).offset) == (p.offset))
                        && (((*((*this).periods_).back()).save) == (p.save))
                        && ((&(*((*this).periods_).back()).name) == (&p.name))
                    {
                        break 'for_body;
                    }
                    if ((i) > (0_usize)) && ((p.begin) <= (-((1_i64) << (59)))) {
                        assign!((*((*this).periods_).back()) = p);
                        (*((*this).periods_).back()).begin = (-9223372036854775807_i64) - (1_i64);
                        break 'for_body;
                    }
                    CxxVector::push_back(
                        ((&raw const (*this).periods_).cast_mut()).bind_lvalue(),
                        (&mut p).bind_lvalue_const(),
                    );
                }
                i.prefix_inc();
            }
        }
        if (width) == (8_usize) {
            let rule: usize =
                (std_chrono_time_zone::__end(LvalueRef::bind(&data), header, 8_usize))
                    .wrapping_add(1_usize);
            let end: usize = (data).find_chars(&['\n' as libc::c_char], rule);
            if ((rule) < ((data).len() - 1)) && ((end) != (usize::MAX)) {
                {
                    temporary!(__tmp_296: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*(&raw const (*this).rule_).cast_mut()) = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_296 = {
                                    let __range = (rule)
                                        ..::std::cmp::min(
                                            (rule).saturating_add((end).wrapping_sub(rule)),
                                            (data).len() - 1,
                                        );
                                    let mut __tmp1 = (data)[__range].to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }
                            ))),
                            vec![0],
                        );
                    }
                };
            }
        }
    }
    unsafe fn __end(
        data: LvalueRef<Const<Vec<libc::c_char>>>,
        mut header: usize,
        mut width: usize,
    ) -> usize {
        let data = data.as_ptr() as *const Vec<libc::c_char>;
        let count: FnPtr<fn(usize) -> usize> = lambda!(
            {
                let data: *const Vec<libc::c_char> = data;
                let header: *mut usize = &mut header;
            },
            |mut i: usize| -> usize {
                return std_chrono_time_zone::__number(
                    LvalueRef::bind(data),
                    ((*header).wrapping_add(20_usize)).wrapping_add((i).wrapping_mul(4_usize)),
                    4_usize,
                ) as usize;
            }
        );
        return ((((((((header).wrapping_add(44_usize))
            .wrapping_add((count.call(3_usize)).wrapping_mul(width)))
        .wrapping_add(count.call(3_usize)))
        .wrapping_add((count.call(4_usize)).wrapping_mul(6_usize)))
        .wrapping_add(count.call(5_usize)))
        .wrapping_add((count.call(2_usize)).wrapping_mul((width).wrapping_add(4_usize))))
        .wrapping_add(count.call(1_usize)))
        .wrapping_add(count.call(0_usize));
    }
    unsafe fn __info(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_chrono_sys_info,
        mut time: i64,
    ) {
        let this = this.as_ptr() as *const std_chrono_time_zone;
        std_chrono_time_zone::__load(LvalueRef::bind(this));
        let mut i: usize = (((*this).periods_).size()).wrapping_sub(1_usize);
        'loop_: while ((i) > (0_usize)) && (((*((*this).periods_).element(i)).begin) > (time)) {
            i.prefix_dec();
        }
        let found: *const std_chrono_time_zone_period = &(*((*this).periods_).element(i));
        if (((i).wrapping_add(1_usize)) == (((*this).periods_).size()))
            && (!(((*this).rule_).len() <= 1))
        {
            object!(
                rule,
                std_chrono___zone_rule::constructor_1(LvalueRef::bind(
                    &(*(&raw const (*this).rule_).cast_mut())
                ))
            );
            if rule.has_summer {
                let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
                std_chrono___zone_rule::info(LvalueRef::bind(&raw const rule), __return, time);
                let _returned_info = ::libcc2rs::ReturnGuard::new({
                    let __object = __return;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
                    }
                });
                if {
                    temporary!(__tmp_297: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                    ( std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_297 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::time_since_epoch ( LvalueRef::bind(&raw const ( * info ) . begin ) , ) ) ) ) ) , ) ) < ( ( * found ) . begin )
                } {
                    {
                        temporary!(__tmp_298: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
                        (*info).begin = {
                            let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                            std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_298, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_298, LvalueRef::bind(& ( * found ) . begin )) ) )) ;
                            __v
                        }
                    };
                }
                _returned_info.release();
                return;
            }
        }
        let info: *mut std_chrono_sys_info = __return as *mut std_chrono_sys_info;
        std_chrono_sys_info::constructor_1(__return);
        let _returned_info = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_299: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).begin = if ((*found).begin) == ((-9223372036854775807_i64) - (1_i64)) {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::min ( )
            } else {
                {
                    let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_299, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_299, LvalueRef::bind(& ( * found ) . begin )) ) )) ;
                    __v
                }
            }
        };
        {
            temporary!(__tmp_300: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).end = if ((i).wrapping_add(1_usize)) == (((*this).periods_).size()) {
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::max ( )
            } else {
                {
                    let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___  = ZeroInitialization::zero_init();
                    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_300, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_300, LvalueRef::bind(& (*(( * this ) . periods_ ).element( ( i ) . wrapping_add ( 1_usize )  )) . begin )) ) )) ;
                    __v
                }
            }
        };
        (*info).offset = {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(&(*found).offset),
            );
            __v
        };
        {
            temporary!(__tmp_301: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            (*info).save = {
                temporary!(
                    __tmp_301,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        &raw mut __tmp_301,
                        LvalueRef::bind(&(*found).save)
                    )
                );
                duration_cast_35(LvalueRef::bind(&mut __tmp_301))
            }
        };
        {
            (*info).abbrev = ((*found).name).clone();
        };
        _returned_info.release();
        return;
    }
}
pub unsafe fn operator_eq_125(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_time_zone_link;
    let b = b.as_ptr() as *const std_chrono_time_zone_link;
    return (&(*a).name_) == (&(*b).name_);
}
pub unsafe fn operator_cmp_126(
    a: LvalueRef<Const<std_chrono_time_zone_link>>,
    b: LvalueRef<Const<std_chrono_time_zone_link>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_time_zone_link;
    let b = b.as_ptr() as *const std_chrono_time_zone_link;
    return StrongOrdering::from(((*a).name_).compare_chars(((*b).name_).chars()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_chrono_time_zone_link {
    name_: Vec<libc::c_char>,
    target_: Vec<libc::c_char>,
}
impl std_chrono_time_zone_link {
    pub unsafe fn constructor_1(
        this: *mut Self,
        name: ParameterObject<Vec<libc::c_char>>,
        target: ParameterObject<Vec<libc::c_char>>,
    ) {
        let name = name.as_ptr() as *mut Vec<libc::c_char>;
        let target = target.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*name), vec![0]));
        (&raw mut (*this).target_).write(std::mem::replace(&mut (*target), vec![0]));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_chrono_time_zone_link>) {
        let _a0 = _a0.as_ptr() as *mut std_chrono_time_zone_link;
        (&raw mut (*this).name_).write(std::mem::replace(&mut (*_a0).name_, vec![0]));
        (&raw mut (*this).target_).write(std::mem::replace(&mut (*_a0).target_, vec![0]));
    }
    pub unsafe fn name(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone_link;
        return basic_string_convert_123(LvalueRef::bind(&(*this).name_));
    }
    pub unsafe fn target(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_chrono_time_zone_link;
        return basic_string_convert_123(LvalueRef::bind(&(*this).target_));
    }
}
static mut loading_124: libcc2rs::LazyStatic<std_mutex> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: std_mutex = {
            let mut __v: std_mutex = ZeroInitialization::zero_init();
            std_mutex::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                &raw mut loading_124,
            )))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::run(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_thread_main,
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__;
        __invoke_72(RvalueRef::bind(&mut (*this).f_));
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>(
            c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                __base
            )
                as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::run(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___cpp2rust_thread_main,
                    std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
                    __base
                )
                    as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
            ))
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        let __p =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
        std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__;
        __invoke_73(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_127(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_36_26__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_113 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_127 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_atomic_padding_cpp_53_22__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_113 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_127 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_128(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_cmp_129(
    mut a: std_thread_id,
    mut b: std_thread_id,
) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_128(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_113(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_113(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_condition_variable {
    cond_: ::libc::pthread_cond_t,
}
impl std_condition_variable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cond_).write(std::mem::zeroed());
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_signal(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_broadcast(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        libc::pthread_cond_wait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = this.as_ptr() as *mut std_condition_variable;
        return &mut (*this).cond_ as *mut ::libc::pthread_cond_t;
    }
    pub unsafe fn wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        lock: LvalueRef<std_unique_lock_std_mutex_>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_cv_status {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        let mut end: ::libc::timespec = __cpp2rust_system_time_114(LvalueRef::bind(time));
        libc::pthread_cond_timedwait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
            (&raw mut end as *mut ::libc::timespec).cast_const(),
        );
        return if {
            temporary!(__tmp_302: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            libcc2rs::is_lt({
                temporary!(__tmp_302 = std_chrono_steady_clock::now());
                operator_cmp_61(LvalueRef::bind(&mut __tmp_302), LvalueRef::bind(time))
            })
        } {
            std_cv_status_no_timeout
        } else {
            std_cv_status_timeout
        };
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_destroy(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_future_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_future_category,
                __base
            )
                as *const std___cpp2rust_future_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_future_category,
                    __base
                ) as *const std___cpp2rust_future_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_future_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_future_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_future_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        return c"future".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Broken promise".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"Broken promise".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Future already retrieved".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Future already retrieved".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Promise already satisfied".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Promise already satisfied".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"No associated state".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"No associated state".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
        __return.write(
            std::slice::from_raw_parts(
                c"Unknown error".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"Unknown error".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub unsafe fn future_category_130() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_131);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_131)).__base);
}
pub unsafe fn make_error_code_132(mut e: std_future_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((future_category_130()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_future_error {
    pub __base: std_logic_error,
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_future_error {
    unsafe fn delete_virtual(__p: *mut std_future_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_ptr() as *mut std_future_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub unsafe fn constructor_1(this: *mut Self, mut e: std_future_errc) {
        {
            temporary!(__tmp_305: std_error_code = ZeroInitialization::zero_init());
            temporary!(__tmp_304: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_303: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_logic_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_303 = {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"std::future_error: ".as_ptr(),
                            libc::strlen(c"std::future_error: ".as_ptr()),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            &(*temporary!(
                                __tmp_304,
                                std_error_code::message(
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_305 = make_error_code_132(e,))))
                                    ),
                                    &raw mut __tmp_304,
                                )
                            )),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write(make_error_code_132(e));
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_future_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.as_ptr() as *const std_future_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_ptr() as *mut std_future_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_306: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_int_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_306,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
                        &raw mut __tmp_306,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_future_int_;
        std___cpp2rust_future_int_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        return *((std___cpp2rust_future_state_int_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        )))
        .as_ptr() as *mut i32);
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        unsafe {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_shared_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_int_ {
    pub __base: std___cpp2rust_promise_int_,
}
impl std_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_int_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_int_;
        std___cpp2rust_promise_int_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn set_value_8(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_promise_int_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_state_int_::set_1_int(
            LvalueRef::bind(
                &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(
                    &raw mut (*this).__base,
                )))
                .as_ptr() as *mut std___cpp2rust_future_state_int_)),
            ),
            RvalueRef::bind(value),
        );
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_base {
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    mutex_: std_mutex,
    cond_: std_condition_variable,
    exception_: ExceptionPtr,
    claimed_: bool,
    ready_: bool,
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_future_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_future_base),
    pub __destroy: unsafe fn(*mut std___cpp2rust_future_base),
    pub is_deferred: unsafe fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: unsafe fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
    pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_future_base))
            .__vptr
            .get()
            .is_deferred;
        __f(this)
    }
    pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_future_base))
            .__vptr
            .get()
            .complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_base) {
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_base;
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        (&raw mut (*this).claimed_).write(false);
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).retrieved_).write(false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        return false;
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
    }
    pub unsafe fn wait(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this));
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn claim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).claimed_ = true;
    }
    pub unsafe fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
    pub unsafe fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).claimed_ = false;
    }
    pub unsafe fn finish(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).ready_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn set_exception(this: LvalueRef<Self>, mut exception: ExceptionPtr) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::claim(LvalueRef::bind(this));
        {
            (*this).exception_ = ::std::mem::take(&mut exception);
        };
    }
    pub unsafe fn abandon(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
            );
            if (*this).claimed_ {
                return;
            }
            (*this).claimed_ = true;
        }
        {
            temporary!(__tmp_308: std_future_error = ZeroInitialization::zero_init());
            temporary!(__tmp_307: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).exception_ = ::std::mem::take(
                    &mut (*(temporary!(
                        __tmp_307 = {
                            temporary!(
                                __tmp_308,
                                std_future_error::constructor_1(
                                    &raw mut __tmp_308,
                                    std_future_errc_broken_promise
                                )
                            );
                            make_exception_ptr_133(ParameterObject::bind(&mut __tmp_308))
                        }
                    ))),
                );
            }
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(this));
    }
    pub unsafe fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).retrieved_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_future_already_retrieved);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).retrieved_ = true;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        if {
            temporary!(__tmp_309: ExceptionPtr = ZeroInitialization::zero_init());
            !(((*this).exception_) == (*temporary!(__tmp_309 = ExceptionPtr::default())))
        } {
            libcc2rs::rethrow_exception((*this).exception_.clone());
        }
    }
    pub unsafe fn wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___(
        this: LvalueRef<Self>,
        time: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> std_future_status {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        let time =  time.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        if std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this).cast_const())) {
            return std_future_status_deferred;
        }
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            if {
                temporary!(__tmp_310: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
                ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_310 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * time ) ) , ) ) ) ) ) , ) ) <= ( 0_i64 )
            } {
                std_unique_lock_std_mutex_::unlock(LvalueRef::bind(&raw mut lock));
                libc::sched_yield();
                return std_future_status_timeout;
            }
            if (   ( std_condition_variable::wait_until_9_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(&raw mut ( * this ) . cond_ ) , LvalueRef ::bind ( & mut lock ) , LvalueRef ::bind ( time ) , ) ) == ( std_cv_status_timeout )   ) && ( ! ( ( * this ) . ready_ ) ) { return std_future_status_timeout ;
}
        }
        return std_future_status_ready;
    }
}
impl Destructible for std___cpp2rust_future_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_int_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef::bind(
            &mut (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                &raw const (*this).value_,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::construct(&raw mut (*this).value_);
    }
    pub unsafe fn set_1_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let value = value.as_ptr() as *mut i32;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind(&raw mut (*this).value_),
                Box::leak(Box::new(*value)) as *mut i32,
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_int_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_81(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
    pub unsafe fn wait_for_3_long_struct_std_ratio_1_(
        this: LvalueRef<Const<Self>>,
        time: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) -> std_future_status {
        let this = this.as_ptr() as *const std___cpp2rust_future_int_;
        let time = time.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        if {
            temporary!(__tmp_311: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            libcc2rs::is_lteq({
                let _a: *const std_chrono_duration_long__std_ratio_1__1__ = time;
                temporary!(__tmp_311 = std_chrono_duration_long__std_ratio_1__1__::zero());
                operator_cmp_43(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_311))
            })
        } {
            return {
                temporary!(__tmp_312: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
                {
                    let __object =
                        &raw mut (*((std___cpp2rust_future_int_::state(LvalueRef::bind(this)))
                            .as_ptr()
                            as *mut std___cpp2rust_future_state_int_))
                            .__base;
                    temporary!(__tmp_312, std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_1(&raw mut __tmp_312) );
                    std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_312 ) , )
                }
            };
        }
        return {
            temporary!(__tmp_313: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                let __object =
                    &raw mut (*((std___cpp2rust_future_int_::state(LvalueRef::bind(this))).as_ptr()
                        as *mut std___cpp2rust_future_state_int_))
                        .__base;
                temporary!(__tmp_313 = __cpp2rust_deadline_115(LvalueRef::bind(time),));
                std___cpp2rust_future_base::wait_until_8_struct_std_chrono_steady_clock_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_313 ) , )
            }
        };
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_80(&raw mut (*this).state_);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_12(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_int_) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_int_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_int_))
                .__base,
        ));
        {
            temporary!(__tmp_314: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_future_int_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_314,
                    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_10(
                        &raw mut __tmp_314,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_int_> {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_81(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_int__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_int_)),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        if !({
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_eq_81(LvalueRef::bind(_p), std::ptr::null_mut())
        }) {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
static mut category_131: libcc2rs::LazyStatic<std___cpp2rust_future_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_future_category = {
                let mut __v: std___cpp2rust_future_category = ZeroInitialization::zero_init();
                std___cpp2rust_future_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_131,
                )))
            });
            __static
        }
    });
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub c: libc::c_char,
    pub s: i16,
}
impl S {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<S>>) -> bool {
        let this = this.as_ptr() as *const S;
        let _a0 = _a0.as_ptr() as *const S;
        return (((*this).c as i32) == ((*_a0).c as i32))
            && (((*this).s as i32) == ((*_a0).s as i32));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d%d%d\n".as_ptr() as *const libc::c_char,
        false as i32,
        true as i32,
        true as i32,
    );
    object!(
        a,
        std_atomic_S_::constructor_2(S {
            c: ('a' as libc::c_char),
            s: 1_i16,
        })
    );
    let mut old: S = std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
        LvalueRef::bind(&raw const a.__base),
        *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
    );
    'loop_: while !({
        let _expected: *mut S = &mut old;
        let _desired: S = S {
            c: (((old.c as i32) + (1)) as libc::c_char),
            s: (((old.s as i32) + (1)) as i16),
        };
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_weak_10(
            LvalueRef::bind(&raw const a.__base),
            LvalueRef::bind(_expected),
            _desired,
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        )
    }) {}
    libc::printf(
        c"%c %d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
            LvalueRef::bind(&raw const a.__base),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        )
        .c as i32,
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
            LvalueRef::bind(&raw const a.__base),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        )
        .s as i32,
    );
    let mut wrong: S = S {
        c: ('z' as libc::c_char),
        s: 1_i16,
    };
    libc::printf(
        c"%d".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_strong_8(
            LvalueRef::bind(&raw const a.__base),
            LvalueRef::bind(&mut wrong),
            <S>::default(),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        ) as i32,
    );
    libc::printf(c" %c\n".as_ptr() as *const libc::c_char, wrong.c as i32);
    object!(
        top,
        std_atomic_S_::constructor_2(S {
            c: ('t' as libc::c_char),
            s: 0_i16,
        })
    );
    object!(threads, CxxVector<std_thread>, |threads| {
        Constructor::construct(threads, ())
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                &mut *CxxVector::emplace_back(
                    (&mut threads).bind_lvalue(),
                    (<RvalueRef<FnPtr<fn()>>>::bind(
                        &mut (lambda!(
                            {
                                let top: *mut std_atomic_S_ = &mut top;
                            },
                            || {
                                {
                                    let mut j: i32 = 0;
                                    'loop_: while (j) < (100) {
                                        'for_body: {
                                            let mut p : S = std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load ( LvalueRef::bind(&raw const ( * top ) . __base ) ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , ) ;
                                            'loop_: while !({
                                                let _expected: *mut S = &mut p;
                                                let _desired: S = S {
                                                    c: p.c,
                                                    s: (((p.s as i32) + (1)) as i16),
                                                };
                                                std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::compare_exchange_weak_10 ( LvalueRef::bind(&raw const ( * top ) . __base ) , LvalueRef ::bind ( _expected ) , _desired ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , )
                                            }) {}
                                        }
                                        j.postfix_inc();
                                    }
                                }
                            }
                        )),
                    ),),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<std_thread> = (threads).begin();
        let mut __end1: RandomAccessIterator<std_thread> = (threads).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let t: *mut std_thread =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_thread));
            std_thread::join(LvalueRef::bind(&raw mut (*t)));
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_object_S__::load(
            LvalueRef::bind(&raw const top.__base),
            *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0),
        )
        .s as i32,
    );
    let mut object: S = S {
        c: ('q' as libc::c_char),
        s: 5_i16,
    };
    object!(
        ref_,
        std_atomic_ref_S_::constructor_1(LvalueRef::bind(&mut object))
    );
    let mut expected: S = object;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     std___cpp2rust_atomic_value_S__std___cpp2rust_atomic_reference_S__::compare_exchange_strong_8 ( LvalueRef::bind(&raw const ref_ . __base ) , LvalueRef ::bind ( & mut expected ) , S { c : ( 'r' as libc::c_char ) , s : 6_i16 , } ,  *libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0)  , ) as i32     ,     object . s as i32     , ) ;
    object!(p, std_promise_int_::constructor_1());
    object!(f, std_future_int_, |f| {
        std___cpp2rust_promise_int_::get_future(LvalueRef::bind(&raw mut p.__base), f)
    });
    {
        temporary!(__tmp_316: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_315: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                let __object = &raw const f.__base;
                temporary!(
                    __tmp_315,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                        &raw mut __tmp_315,
                        LvalueRef::bind(temporary!(__tmp_316 = 0))
                    )
                );
                std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_315),
                )
            }) == (std_future_status_timeout)) as i32,
        )
    };
    object!(setter, std_thread, |setter| {
        temporary!(__tmp_317: FnPtr<fn()> = ZeroInitialization::zero_init());
        std_thread::constructor_2_2(
            setter,
            RvalueRef::bind(temporary!(
                __tmp_317 = lambda!(
                    {
                        let p: *mut std_promise_int_ = &mut p;
                    },
                    || {
                        {
                            temporary!(__tmp_318: i32 = ZeroInitialization::zero_init());
                            {
                                temporary!(__tmp_318 = 3);
                                std_promise_int_::set_value_8(
                                    LvalueRef::bind(&raw mut (*p)),
                                    RvalueRef::bind(&mut __tmp_318),
                                )
                            }
                        };
                    }
                )
            )),
        )
    });
    'loop_: while {
        temporary!(__tmp_320: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_319: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        ({
            let __object = &raw const f.__base;
            temporary!(
                __tmp_319,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_2(
                    &raw mut __tmp_319,
                    LvalueRef::bind(temporary!(__tmp_320 = 0))
                )
            );
            std___cpp2rust_future_int_::wait_for_3_long_struct_std_ratio_1_(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut __tmp_319),
            )
        }) != (std_future_status_ready)
    } {}
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_future_int_::get(LvalueRef::bind(&raw mut f)),
    );
    std_thread::join(LvalueRef::bind(&raw mut setter));
    0
}
pub unsafe fn make_exception_ptr_133(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut std_future_error;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_future_error =
                    Box::leak(Box::new(<std_future_error>::zero_init()));
                std_future_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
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
pub unsafe fn allocator_operator_EqualEqual_134(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_period>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone_period>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone_period>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_135(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_136(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_time_zone_link>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_time_zone_link>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_time_zone_link>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_137(
    _a0: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_chrono_leap_second>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_chrono_leap_second>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_chrono_leap_second>;
    return true;
}
pub unsafe fn basic_string_convert_123(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn char_traits_eq_68(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_67(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_122(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_chrono_time_zone_link
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_126(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_1(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_leap_second {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_period {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone_period::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_time_zone_period {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_chrono_leap_second {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone::constructor_2(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_chrono_time_zone_link {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_chrono_time_zone_link::constructor_2(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_int__ {
    __empty: EmptyObject,
}
impl MoveAssignable for std_future_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_promise_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_promise_int_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_0);
    libcc2rs::LazyStatic::get(&raw mut __refers_4);
    libcc2rs::LazyStatic::get(&raw mut __refers_5);
    libcc2rs::LazyStatic::get(&raw mut num_7);
    libcc2rs::LazyStatic::get(&raw mut den_9);
    libcc2rs::LazyStatic::get(&raw mut num_11);
    libcc2rs::LazyStatic::get(&raw mut den_12);
    libcc2rs::LazyStatic::get(&raw mut num_13);
    libcc2rs::LazyStatic::get(&raw mut den_14);
    libcc2rs::LazyStatic::get(&raw mut num_15);
    libcc2rs::LazyStatic::get(&raw mut den_16);
    libcc2rs::LazyStatic::get(&raw mut num_17);
    libcc2rs::LazyStatic::get(&raw mut den_18);
    libcc2rs::LazyStatic::get(&raw mut num_19);
    libcc2rs::LazyStatic::get(&raw mut den_20);
    libcc2rs::LazyStatic::get(&raw mut num_21);
    libcc2rs::LazyStatic::get(&raw mut den_22);
    libcc2rs::LazyStatic::get(&raw mut num_24);
    libcc2rs::LazyStatic::get(&raw mut den_25);
    libcc2rs::LazyStatic::get(&raw mut is_steady_63);
    libcc2rs::LazyStatic::get(&raw mut is_steady_64);
    libcc2rs::LazyStatic::get(&raw mut npos_66);
    libcc2rs::LazyStatic::get(&raw mut last_82);
    libcc2rs::LazyStatic::get(&raw mut January_109);
    libcc2rs::LazyStatic::get(&raw mut unique_116);
    libcc2rs::LazyStatic::get(&raw mut nonexistent_117);
    libcc2rs::LazyStatic::get(&raw mut ambiguous_118);
}
