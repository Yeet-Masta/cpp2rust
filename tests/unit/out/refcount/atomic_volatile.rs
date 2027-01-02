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
    pub static memory_order_relaxed_0: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_relaxed));
);
thread_local!(
    pub static memory_order_seq_cst_1: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
pub fn __cpp2rust_clear_padding_2(value: LvalueRef<P>) {
    let value = value.as_pointer();
    {
        let _ = (value).clone();
    };
}
pub fn __cpp2rust_clear_padding_3(_a0: LvalueRef<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_clear_padding_4(_a0: LvalueRef<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_clear_padding_5(_a0: LvalueRef<f32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_clear_padding_6(_a0: LvalueRef<Ptr<i32>>) {
    let _a0 = _a0.as_pointer();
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
#[byte_size(4)]
pub struct std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_P_,
}
impl std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> P {
        let this = this.const_cast();
        let value: Value<P> = Rc::new(RefCell::new(
            *({
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            })
            .upgrade()
            .deref(),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        }));
        return *value.borrow();
    }
    pub fn exchange(this: LvalueRef<Const<Self>>, value: P, mut _a1: std_memory_order) -> P {
        let this = this.const_cast();
        let value: Value<P> = Rc::new(RefCell::new(value));
        {
            __cpp2rust_clear_padding_2(LvalueRef::bind(value.as_pointer()))
        };
        let old: Value<P> = Rc::new(RefCell::new(*value.borrow()));
        (old.as_pointer()).write(::libcc2rs::atomic_exchange(
            {
                std___cpp2rust_atomic_object_P_::__object(LvalueRef::bind(field_ptr!(this, __base)))
            },
            (value.as_pointer()).read(),
        ));
        return *old.borrow();
    }
}
impl Default for std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__ {
                __base: <std___cpp2rust_atomic_object_P_>::default(),
            }
        }
    }
}
impl std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<f32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_float_::constructor_2(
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
pub struct std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_object_float_,
}
impl std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> f32 {
        let this = this.const_cast();
        let value: Value<f32> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .read(),
        ));
        (value.as_pointer()).write(::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        }));
        return *value.borrow();
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<f32>,
        desired: f32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        let expected = expected.as_pointer();
        let desired: Value<f32> = Rc::new(RefCell::new(desired));
        {
            __cpp2rust_clear_padding_5(LvalueRef::bind((expected).clone()))
        };
        {
            __cpp2rust_clear_padding_5(LvalueRef::bind(desired.as_pointer()))
        };
        {
            return ::libcc2rs::atomic_compare_exchange(
                {
                    std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(field_ptr!(
                        this, __base
                    )))
                },
                (expected).clone(),
                (desired.as_pointer()).read(),
                |__a, __b| __a == __b,
            );
        }
        let found: Value<f32> = Rc::new(RefCell::new(expected.read()));
        'loop_: while !(::libcc2rs::atomic_compare_exchange(
            {
                std___cpp2rust_atomic_object_float_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            found.as_pointer(),
            (desired.as_pointer()).read(),
            |__a, __b| __a == __b,
        )) {
            let value: Value<f32> = Rc::new(RefCell::new(*found.borrow()));
            {
                __cpp2rust_clear_padding_5(LvalueRef::bind(value.as_pointer()))
            };
            if ((value.as_pointer()).to_any())
                .memcmp(&((expected).to_any()), ::std::mem::size_of::<f32>())
                != 0
            {
                {
                    let mut __tmp_0 = { (expected).to_any() };
                    (__tmp_0).memcpy(
                        &((found.as_pointer()).to_any()),
                        ::std::mem::size_of::<f32>(),
                    );
                    (__tmp_0).clone()
                };
                return false;
            }
        }
        return true;
    }
}
impl Default for std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ {
                __base: <std___cpp2rust_atomic_object_float_>::default(),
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        });
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
    }
    pub fn store(this: LvalueRef<Const<Self>>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.const_cast();
        ::libcc2rs::atomic_store(
            {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            value,
        );
    }
    pub fn compare_exchange_strong_8(
        this: LvalueRef<Const<Self>>,
        expected: LvalueRef<i32>,
        mut desired: i32,
        mut _a2: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        let expected = expected.as_pointer();
        return ::libcc2rs::atomic_compare_exchange(
            {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            (expected).clone(),
            desired,
            |__a, __b| __a == __b,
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
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
    }
    pub fn store(this: LvalueRef<Const<Self>>, mut value: bool, mut _a1: std_memory_order) {
        let this = this.const_cast();
        ::libcc2rs::atomic_store(
            {
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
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
impl std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> Ptr<i32> {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
    }
    pub fn store(this: LvalueRef<Const<Self>>, mut value: Ptr<i32>, mut _a1: std_memory_order) {
        let this = this.const_cast();
        ::libcc2rs::atomic_store(
            {
                std___cpp2rust_atomic_object_int_ptr_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            (value).clone(),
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
impl std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__ {
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> i32 {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load({
            std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
    }
    pub fn store(this: LvalueRef<Const<Self>>, mut value: i32, mut _a1: std_memory_order) {
        let this = this.const_cast();
        ::libcc2rs::atomic_store(
            {
                std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            value,
        );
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Const<Self>>, mut n: i32, mut _a1: std_memory_order) -> i32 {
        let this = this.const_cast();
        return {
            let __p = {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            };
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).0
        };
    }
    pub fn operator_post_inc_8(this: LvalueRef<Const<Self>>, mut _a0: i32) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
                LvalueRef::bind(this.clone()),
                1,
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
    }
    pub fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: i32) -> i32 {
        let this = this.const_cast();
        return {
            let __p = {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            };
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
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
impl std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__ {
    pub fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: i32) -> i32 {
        let this = this.const_cast();
        return {
            let __p = {
                std___cpp2rust_atomic_reference_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            };
            let __a = n;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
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
impl std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ { __base : <std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
        }
    }
}
impl std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<f32>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::constructor_2_1(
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
pub struct std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__,
}
impl std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn fetch_add(this: LvalueRef<Const<Self>>, mut n: f32, mut _a1: std_memory_order) -> f32 {
        let this = this.const_cast();
        let value: Value<f32> = Rc::new(RefCell::new({
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::load(
                LvalueRef::bind(field_ptr!(this, __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }));
        'loop_: while !({
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( value .as_pointer() ) , {   (*value.borrow()) + n    } , memory_order_seq_cst_1 .with(|rc| *rc.borrow()) , )
        }) {}
        return *value.borrow();
    }
    pub fn operator_add_assign(this: LvalueRef<Const<Self>>, mut n: f32) -> f32 {
        let this = this.const_cast();
        return ({
            std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::fetch_add(
                LvalueRef::bind(this.clone()),
                n,
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) + n;
    }
}
impl Default for std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ { __base : <std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__ >::default() , }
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
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_3(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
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
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_4(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<bool> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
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
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_P_ {
    #[offset(0)]
    #[byte_size(4)]
    value_: P,
}
impl std___cpp2rust_atomic_object_P_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<P>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_2(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
impl Default for std___cpp2rust_atomic_object_P_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_P_ {
                value_: <P>::default(),
            }
        }
    }
}
thread_local!(
    static __refers_16: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_atomic_object_float_ {
    #[offset(0)]
    value_: f32,
}
impl std___cpp2rust_atomic_object_float_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<f32>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_5(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<f32> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
impl Default for std___cpp2rust_atomic_object_float_ {
    fn default() -> Self {
        { std___cpp2rust_atomic_object_float_ { value_: 0_f32 } }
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
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_6(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<i32>> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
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
pub fn __cpp2rust_atomic_wait_18(
    object: LvalueRef<Const<std_atomic_ref_int_>>,
    old: LvalueRef<Const<i32>>,
) {
    let object = object.const_cast();
    let old = old.const_cast();
    let expected: Value<i32> = Rc::new(RefCell::new(old.read()));
    {
        __cpp2rust_clear_padding_3(LvalueRef::bind(expected.as_pointer()))
    };
    'loop_: while true {
        let value: Value<i32> = Rc::new(RefCell::new({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(object, __base), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }));
        {
            __cpp2rust_clear_padding_3(LvalueRef::bind(value.as_pointer()))
        };
        if ((value.as_pointer()).to_any()).memcmp(
            &((expected.as_pointer()).to_any()),
            ::std::mem::size_of::<i32>(),
        ) != 0
        {
            return;
        }
        {
            libcc2rs::yield_turn();
            0
        };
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
    pub fn operator_assign_7(this: LvalueRef<Self>, mut value: bool) -> bool {
        let this = this.as_pointer();
        {
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
                LvalueRef::bind(field_ptr!(this, __base)),
                value,
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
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
    pub fn operator_assign_6(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                value,
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
        return value;
    }
    pub fn operator_assign_7(this: LvalueRef<Self>, mut value: i32) -> i32 {
        let this = this.as_pointer();
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                value,
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_P_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__,
}
impl std_atomic_P_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: P) {
        let value: Value<P> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_P_ {
    fn default() -> Self {
        {
            std_atomic_P_ {
                __base: <std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__>::default(
                ),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_atomic_float_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__,
}
impl std_atomic_float_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: f32) {
        let value: Value<f32> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
impl Default for std_atomic_float_ {
    fn default() -> Self {
        {
            std_atomic_float_ { __base : <std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__ >::default() , }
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
impl std_atomic_int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<i32>) {
        let value: Value<Ptr<i32>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
    pub fn operator_assign_7(this: LvalueRef<Self>, mut value: Ptr<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::store(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                (value).clone(),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        };
        return value;
    }
}
impl Default for std_atomic_int_ptr_ {
    fn default() -> Self {
        {
            std_atomic_int_ptr_ { __base : <std___cpp2rust_atomic_pointer_int_ptr__std___cpp2rust_atomic_object_int_ptr__ >::default() , }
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
        return ::libcc2rs::VolatileAccess::new().get({ field!(this, object_).cloned() });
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
impl std_atomic_ref_int_ {
    pub fn constructor_1(this: Ptr<Self>, object: LvalueRef<i32>) {
        let object = object.as_pointer();
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind((object).clone()),
        );
    }
    pub fn wait(this: LvalueRef<Const<Self>>, old: i32, mut _a1: std_memory_order) {
        let this = this.const_cast();
        let old: Value<i32> = Rc::new(RefCell::new(old));
        {
            __cpp2rust_atomic_wait_18(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(old.as_pointer()),
            )
        };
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
    pub fn constructor_2(this: Ptr<Self>, mut value: i32) {
        field!(this, value_).write(value != 0);
    }
    pub fn test_and_set(this: LvalueRef<Self>, mut _a0: std_memory_order) -> bool {
        let this = this.as_pointer();
        return ::libcc2rs::atomic_exchange(field_ptr!(this, value_), true);
    }
    pub fn clear(this: LvalueRef<Self>, mut _a0: std_memory_order) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store(field_ptr!(this, value_), false);
    }
    pub fn test(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load(field_ptr!(this, value_));
    }
    pub fn wait(this: LvalueRef<Const<Self>>, mut old: bool, mut _a1: std_memory_order) {
        let this = this.const_cast();
        'loop_: while (({
            std_atomic_flag::test(
                LvalueRef::bind(this.clone()),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) as i32)
            == (old as i32)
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
pub fn atomic_fetch_add_21(mut a: Ptr<std_atomic_int_>, mut n: i32) -> i32 {
    return {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(field_ptr!(a, __base)),
            n,
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
}
pub fn atomic_flag_test_and_set_22(mut flag: Ptr<std_atomic_flag>) -> bool {
    return {
        std_atomic_flag::test_and_set(
            LvalueRef::bind(flag),
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub a: i16,
    #[offset(2)]
    pub b: i16,
}
thread_local!(
    pub static counter_23: Value<std_atomic_int_> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_int_::constructor_2(__v.as_pointer(), 1);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static flag_24: Value<std_atomic_flag> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_flag> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_flag::constructor_2(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    #[byte_size(1)]
    pub stop: std_atomic_bool_,
    #[offset(4)]
    pub n: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        std_atomic_bool_::constructor_2(field_ptr!(this, stop), false);
        field!(this, n).write(0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_post_inc_8(
        LvalueRef::bind(field_ptr!(counter_23.with(|v| v.as_pointer()), __base)),
        0,
    );
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_add_assign(
        LvalueRef::bind(field_ptr!(counter_23.with(|v| v.as_pointer()), __base)),
        4,
    );
    std_atomic_int_::operator_assign_7(LvalueRef::bind(counter_23.with(|v| v.as_pointer())), 7);
    {
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::fetch_add(
            LvalueRef::bind(field_ptr!(counter_23.with(|v| v.as_pointer()), __base)),
            2,
            memory_order_relaxed_0.with(|rc| *rc.borrow()),
        )
    };
    let expected: Value<i32> = Rc::new(RefCell::new(9));
    printf!(
        b"%d %d\n",
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::compare_exchange_strong_8 ( LvalueRef::bind(field_ptr!(field_ptr!(counter_23.with(|v| v.as_pointer()) , __base) , __base) ) , LvalueRef ::bind ( expected .as_pointer() ) , 20 , memory_order_seq_cst_1 .with(|rc| *rc.borrow()) , )
        }) as i32,
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(
                    field_ptr!(counter_23.with(|v| v.as_pointer()), __base),
                    __base
                )),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }
    );
    let mut v: i32 = {
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
            LvalueRef::bind(field_ptr!(
                field_ptr!(counter_23.with(|v| v.as_pointer()), __base),
                __base
            )),
        )
    };
    printf!(b"%d %d\n", v, {
        atomic_fetch_add_21(counter_23.with(|v| v.as_pointer()), 1)
    });
    printf!(
        b"%d",
        ({
            std_atomic_flag::test_and_set(
                LvalueRef::bind(flag_24.with(|v| v.as_pointer())),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) as i32
    );
    printf!(
        b"%d\n",
        ({ atomic_flag_test_and_set_22(flag_24.with(|v| v.as_pointer()),) }) as i32
    );
    object!(s, S::constructor_1());
    std_atomic_bool_::operator_assign_7(LvalueRef::bind(field_ptr!(s.as_pointer(), stop)), true);
    {
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::store(
            LvalueRef::bind(field_ptr!(field_ptr!(s.as_pointer(), stop), __base)),
            !({
                std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::to_bool(
                    LvalueRef::bind(field_ptr!(field_ptr!(s.as_pointer(), stop), __base)),
                )
            }),
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(s.as_pointer(), stop), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) as i32
    );
    object!(p, std_atomic_P_::constructor_2(P { a: 1_i16, b: 2_i16 }));
    let mut old: P = {
        std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::exchange(
            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
            P { a: 3_i16, b: 4_i16 },
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
    printf!(b"%d %d\n", old.a as i32, {
        ({
            std___cpp2rust_atomic_value_P__std___cpp2rust_atomic_object_P__::load(
                LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        })
        .b
    } as i32);
    object!(f, std_atomic_float_::constructor_2(1.5_f32));
    std___cpp2rust_atomic_float_float__std___cpp2rust_atomic_object_float__::operator_add_assign(
        LvalueRef::bind(field_ptr!(f.as_pointer(), __base)),
        2_f32,
    );
    printf!(
        b"%g\n",
        ({
            std___cpp2rust_atomic_value_float__std___cpp2rust_atomic_object_float__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(f.as_pointer(), __base), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) as f64
    );
    let x: Value<i32> = Rc::new(RefCell::new(5));
    let y: Value<i32> = Rc::new(RefCell::new(6));
    object!(q, std_atomic_int_ptr_::constructor_2(x.as_pointer()));
    std_atomic_int_ptr_::operator_assign_7(LvalueRef::bind(q.as_pointer()), y.as_pointer());
    printf!(
        b"%d\n",
        ({
            std___cpp2rust_atomic_scalar_int_ptr__std___cpp2rust_atomic_object_int_ptr__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(q.as_pointer(), __base), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        })
        .read()
    );
    object!(
        r,
        std_atomic_ref_int_::constructor_1(LvalueRef::bind(x.as_pointer()))
    );
    {
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_reference_int__::store(
            LvalueRef::bind(field_ptr!(field_ptr!(r.as_pointer(), __base), __base)),
            8,
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
    std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_reference_int__::operator_add_assign(
        LvalueRef::bind(field_ptr!(r.as_pointer(), __base)),
        1,
    );
    {
        std_atomic_ref_int_::wait(
            LvalueRef::bind(r.as_pointer()),
            3,
            memory_order_seq_cst_1.with(|rc| *rc.borrow()),
        )
    };
    printf!(b"%d\n", *x.borrow());
    let cx: Ptr<i32> = x.as_pointer();
    let a: Value<std_atomic_int_> = Rc::new(RefCell::new(<std_atomic_int_>::default()));
    std_atomic_int_::operator_assign_6(LvalueRef::bind(a.as_pointer()), 4);
    printf!(
        b"%d %d\n",
        {
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                LvalueRef::bind(field_ptr!(field_ptr!(a.as_pointer(), __base), __base)),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        },
        ({
            std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::to_i32(
                LvalueRef::bind(field_ptr!(field_ptr!(a.as_pointer(), __base), __base)),
            )
        }) as i32
    );
    object!(t, std_atomic_flag::constructor_2(true as i32));
    printf!(
        b"%d\n",
        ({
            std_atomic_flag::test(
                LvalueRef::bind(t.as_pointer()),
                memory_order_seq_cst_1.with(|rc| *rc.borrow()),
            )
        }) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_relaxed_0.with(|_| ());
    let _ = memory_order_seq_cst_1.with(|_| ());
    let _ = __refers_16.with(|_| ());
    let _ = counter_23.with(|_| ());
    let _ = flag_24.with(|_| ());
}
