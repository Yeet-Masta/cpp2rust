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
pub fn __cpp2rust_clear_padding_1(_a0: LvalueRef<i32>) {
    let _a0 = _a0.as_pointer();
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
    pub fn operator_inc_10(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            let __p = {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            };
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_add(__a)).1
        };
    }
    pub fn operator_dec_11(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            let __p = {
                std___cpp2rust_atomic_object_int_::__object(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __base
                )))
            };
            let __a = 1;
            ::libcc2rs::atomic_update(__p, |__v: i32| __v.wrapping_sub(__a)).1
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
                __cpp2rust_clear_padding_1(LvalueRef::bind(field_ptr!(this, value_)))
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
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_atomic_std_shared_ptr_A__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__,
}
impl std_atomic_std_shared_ptr_A__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, value: ParameterObject<std_shared_ptr_A_>) {
        let value = value.as_pointer();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_0,
                    std_shared_ptr_A_::constructor_12(
                        __tmp_0.as_pointer(),
                        RvalueRef::bind((value).clone())
                    )
                )),
            )
        };
    }
    pub fn operator_assign_7(this: LvalueRef<Self>, mut _a0: AnyPtr) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, __base);
                temporary!(
                    __tmp_1,
                    std_shared_ptr_A_::constructor_2(
                        __tmp_1.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::store(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(__tmp_1.as_pointer()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }
        };
    }
}
impl Default for std_atomic_std_shared_ptr_A__ {
    fn default() -> Self {
        {
            std_atomic_std_shared_ptr_A__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__>::default(),
            }
        }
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
pub struct std_less_std___control_block_ptr_ {}
impl std_less_std___control_block_ptr_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Ptr<std___control_block>>>,
        b: LvalueRef<Const<Ptr<std___control_block>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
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
pub fn __invoke_4(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call()
        };
        return;
    }
}
pub fn __invoke_5(f: RvalueRef<FnPtr<fn()>>) {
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
                LvalueRef::bind(({ generic_category_7() }).const_cast()),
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
                category_: (({ generic_category_7() }).const_cast()),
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
                LvalueRef::bind(({ system_category_8() }).const_cast()),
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
                category_: (({ system_category_8() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_9(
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
            temporary!(__tmp_2: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_9(
                    LvalueRef::bind(__tmp_2.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_7() }).const_cast()),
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
pub fn generic_category_7() -> LvalueRef<Const<std_error_category>> {
    let _ = category_10.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_10.with(|v| v.as_pointer()), __base));
}
pub fn system_category_8() -> LvalueRef<Const<std_error_category>> {
    let _ = category_11.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_11.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_3, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_3.as_pointer(),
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
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_5, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_5.as_pointer(),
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
            temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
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
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_7 = Rc::new(RefCell::new({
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
    static category_10: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_10.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_11: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_11.with(Value::clone).as_pointer(),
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
impl std_shared_ptr_A_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<A>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_A_::__new_block_40_struct_A((p).clone(), FalseType) });
        {
            std_shared_ptr_A_::__share_this_44_struct_A(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_A_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_A_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<A>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_A_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<A>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_A_>) {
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_8: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_8 = Rc::new(RefCell::new(<std_shared_ptr_A_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    pub fn owner_before_36_struct_A(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            temporary!(__tmp_9: Value<std_less_std___control_block_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_9 =
                            Rc::new(RefCell::new(<std_less_std___control_block_ptr_>::default()))
                    )),
                    LvalueRef::bind(field_ptr!(this, block_)),
                    LvalueRef::bind(field_ptr!(other, block_)),
                )
            }
        };
    }
    fn __new_block_40_struct_A(mut p: Ptr<A>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(4usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_A_ as ZeroInitialization>::zero_init());
                    std___pointer_block_A_::constructor_1(__p.clone(), (p).clone());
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
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_A_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<A>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_A(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_A_::__share_43_struct_A_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_A_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_A_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_10: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_10,
                        std_shared_ptr_A_::constructor_10(
                            __tmp_10.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_A_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_A_>,
    ) -> LvalueRef<std_shared_ptr_A_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_11: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_A_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_11,
                        std_shared_ptr_A_::constructor_12(
                            __tmp_11.as_pointer(),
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
impl Default for std_shared_ptr_A_ {
    fn default() -> Self {
        {
            std_shared_ptr_A_ {
                pointer_: Ptr::<A>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_A_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_A_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_A_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_A_ {
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_A_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_weak_ptr_A_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<A>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn lock(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_A_>) {
        let this = this.const_cast();
        let result: Ptr<std_shared_ptr_A_> = __return.clone();
        __return.write(<std_shared_ptr_A_>::default());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        if { std___control_block::acquire_used(field!(this, block_).cloned()) } {
            field!(result, pointer_).write(field!(this, pointer_).cloned());
            field!(result, block_).write(field!(this, block_).cloned());
        }
        _returned_result.release();
        return;
    }
}
impl Destructible for std_weak_ptr_A_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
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
pub struct std___pointer_block_A_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<A>,
}
impl std___pointer_block_A_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_A_>(c"St15__pointer_blockI1AE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_A_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                std___pointer_block_A_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_A_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_A_>(offset_of_field!(
                    std___pointer_block_A_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_A_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_A_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_A_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_A_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_A_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<A>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_A_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_A_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_A_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_A_ {}
impl std_weak_ptr_A_ {}
pub fn make_shared_12(__return: Ptr<std_shared_ptr_A_>, args: LvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<A> = {
        let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
        A::constructor_1(__p.clone(), args.read());
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_13(__return: Ptr<std_shared_ptr_A_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<A> = {
        let __p = Ptr::alloc(<A as ZeroInitialization>::zero_init());
        A::constructor_1(__p.clone(), args.read());
        __p
    };
    std_shared_ptr_A_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_lock {
    #[offset(0)]
    #[byte_size(8)]
    locked_: Ptr<bool>,
}
impl std___cpp2rust_lock {
    pub fn constructor_1(this: Ptr<Self>, locked: LvalueRef<bool>) {
        let locked = locked.as_pointer();
        field!(this, locked_).write((locked).clone());
        'loop_: while ::libcc2rs::atomic_exchange((field!(this, locked_).cloned()).clone(), true) {
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store((field!(this, locked_).cloned()).clone(), false);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    #[offset(0)]
    #[byte_size(16)]
    value_: std_shared_ptr_A_,
    #[offset(16)]
    locked_: bool,
}
impl std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: ParameterObject<std_shared_ptr_A_>) {
        let value = value.as_pointer();
        std_shared_ptr_A_::constructor_12(
            field_ptr!(this, value_),
            RvalueRef::bind((value).clone()),
        );
        field!(this, locked_).write(false);
    }
    pub fn store(
        this: LvalueRef<Self>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a1: std_memory_order,
    ) {
        let value = value.as_pointer();
        let this = this.as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
        );
        {
            std_shared_ptr_A_::swap(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn load(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_shared_ptr_A_>,
        mut _a0: std_memory_order,
    ) {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
        );
        std_shared_ptr_A_::constructor_10(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, value_)),
        );
        return;
    }
    pub fn compare_exchange_strong_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_A_>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_pointer();
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        let found: Value<std_shared_ptr_A_> = Rc::new(RefCell::new(<std_shared_ptr_A_>::default()));
        let _dtor_found = DestroyGuard::new(&found);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
            );
            if {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__holds(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    LvalueRef::bind((expected).clone()),
                )
            } {
                {
                    std_shared_ptr_A_::swap(
                        LvalueRef::bind(found.as_pointer()),
                        LvalueRef::bind(field_ptr!(this, value_)),
                    )
                };
                {
                    std_shared_ptr_A_::swap(
                        LvalueRef::bind(field_ptr!(this, value_)),
                        LvalueRef::bind((value).clone()),
                    )
                };
                return true;
            }
            assign!(found = *field_ptr!(this, value_));
        }
        assign!(expected = RvalueRef(found));
        return false;
    }
    pub fn compare_exchange_weak_13(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_A_>,
        value: ParameterObject<std_shared_ptr_A_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_pointer();
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        return {
            temporary!(__tmp_12: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_12,
                    std_shared_ptr_A_::constructor_12(
                        __tmp_12.as_pointer(),
                        RvalueRef::bind((value).clone())
                    )
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::compare_exchange_strong_11(
                    LvalueRef::bind(__object),
                    LvalueRef::bind((expected).clone()),
                    ParameterObject::bind(__tmp_12.as_pointer()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }
        };
    }
    fn __holds(
        value: LvalueRef<Const<std_shared_ptr_A_>>,
        other: LvalueRef<Const<std_shared_ptr_A_>>,
    ) -> bool {
        let value = value.const_cast();
        let other = other.const_cast();
        return (!({
            std_shared_ptr_A_::owner_before_36_struct_A(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind((other).clone()),
            )
        })) && (!({
            std_shared_ptr_A_::owner_before_36_struct_A(
                LvalueRef::bind((other).clone()),
                LvalueRef::bind((value).clone()),
            )
        })) && ({
            {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__pointer_18_struct_A(
                    LvalueRef::bind((value).clone()),
                )
            }
        } == {
            {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::__pointer_18_struct_A(
                    LvalueRef::bind((other).clone()),
                )
            }
        });
    }
    fn __pointer_18_struct_A(p: LvalueRef<Const<std_shared_ptr_A_>>) -> AnyPtr {
        let p = p.const_cast();
        return ({ std_shared_ptr_A_::get(LvalueRef::bind((p).clone())) }).to_any();
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__ {
                value_: <std_shared_ptr_A_>::default(),
                locked_: false,
            }
        }
    }
}
pub fn __cpp2rust_check_thread_15(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_7() }).const_cast()),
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
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(48)]
pub struct std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(32)]
    f_: FnPtr<fn()>,
    #[offset(40)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(field!(_a0, args_).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        {
            __invoke_4(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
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
pub struct std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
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
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >(c"St22__cpp2rust_thread_callIZ4mainE3$_0JEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(field!(_a0, args_).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        {
            __invoke_5(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
pub fn __cpp2rust_run_thread_16(mut main: AnyPtr) -> AnyPtr {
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
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_27_28__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_15 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_16)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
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
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_atomic_shared_ptr_threads_cpp_48_28__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_15 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_16)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
pub fn operator_eq_17(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_cmp_18(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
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
        return !({ operator_eq_17(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_15(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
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
            __cpp2rust_check_thread_15(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub value: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_inc_10(
            LvalueRef::bind(field_ptr!(count_19.with(|v| v.as_pointer()), __base)),
        );
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__::operator_dec_11(
            LvalueRef::bind(field_ptr!(count_19.with(|v| v.as_pointer()), __base)),
        );
    }
}
libcc2rs::shared_static!(
    pub static count_19: Value<std_atomic_int_> = Rc::new(RefCell::new({
        let __v: Value<std_atomic_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_int_::constructor_2(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(strong, CxxVector<std_shared_ptr_A_>, |strong| {
            CxxVector::construct(strong.clone(), ())
        });
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (*i.borrow()) < 20 {
                'for_body: {
                    {
                        temporary!(__tmp_13: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back(
                            (strong.as_pointer()).bind_lvalue(),
                            (temporary!(__tmp_13, {
                                make_shared_12(
                                    __tmp_13.as_pointer(),
                                    LvalueRef::bind(i.as_pointer()),
                                )
                            }))
                            .bind_rvalue(),
                        )
                    };
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        object!(weak, CxxVector<std_weak_ptr_A_>, |weak| {
            temporary!(__tmp_14: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<CxxAllocator<std_weak_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_14 = Rc::new(RefCell::new((*strong.borrow()).begin())));
                temporary!(__tmp_15 = Rc::new(RefCell::new((*strong.borrow()).end())));
                temporary!(__tmp_16 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                vector_construct_values_20(
                    weak.clone(),
                    ParameterObject::bind(__tmp_14.as_pointer()),
                    ParameterObject::bind(__tmp_15.as_pointer()),
                    LvalueRef::bind(__tmp_16.as_pointer()),
                )
            }
        });
        object!(mut threads, CxxVector<std_thread>, |threads| {
            CxxVector::construct(threads, ())
        });
        object!(expired, std_atomic_int_::constructor_2(0));
        {
            let t: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while (*t.borrow()) < 4 {
                'for_body: {
                    CxxVector::emplace_back( &mut threads  , (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let t : Value<i32 > = Rc::new(RefCell::new( *t.borrow()  )) ;
let weak : Ptr< CxxVector<std_weak_ptr_A_> > = weak .as_pointer() ;
let expired : Ptr< std_atomic_int_ > = expired .as_pointer() ;
let strong : Ptr< CxxVector<std_shared_ptr_A_> > = strong .as_pointer() ;
} , | | { { let mut i : i32 = 0 ;
;
;
'loop_: while   i < 2000   { 'for_body: { object!(w, std_weak_ptr_A_::constructor_2(LvalueRef::bind( { ( *weak.upgrade().deref()  ).element( {   (   (   i + (*t.borrow())   ) % 20   ) as usize    } ) }  ))); ;
;
{ object!(p,  std_shared_ptr_A_  , |p| ( { std_weak_ptr_A_::lock ( LvalueRef::bind(w .as_pointer() ) , p.clone() , ) } ) ); ;
;
if   { std_shared_ptr_A_::to_bool ( LvalueRef::bind(p .as_pointer() ) , ) }   { object!(q, std_shared_ptr_A_::constructor_10(LvalueRef::bind(p .as_pointer() ))); ;
;
object!(again, std_weak_ptr_A_::constructor_4_1(LvalueRef::bind(q .as_pointer() ))); ;
;
} else { std___cpp2rust_atomic_integer_int__std___cpp2rust_atomic_object_int__ :: operator_inc_10 ( LvalueRef::bind(field_ptr!(expired , __base) ) , ) ;
} } if (   (*t.borrow()) == 0   ) && (   ( i % 100 ) == 0   ) {   { std_shared_ptr_A_::reset ( LvalueRef::bind( { ( *strong.upgrade().deref()  ).element(   (   i / 100   ) as usize    ) }  ) , ) }   ;
} } i . postfix_inc () ;
} } } ) ))).as_pointer() ),)) ;
                }
                (*t.borrow_mut()).postfix_inc();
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
        printf!(
            b"%d %d\n",
            {
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                    LvalueRef::bind(field_ptr!(
                        field_ptr!(count_19.with(|v| v.as_pointer()), __base),
                        __base
                    )),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            },
            (({
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                    LvalueRef::bind(field_ptr!(field_ptr!(expired.as_pointer(), __base), __base)),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }) > 0) as i32
        );
    }
    object!(shared, std_atomic_std_shared_ptr_A__, |shared| {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_atomic_std_shared_ptr_A__::constructor_3(
            shared.clone(),
            ParameterObject::bind(temporary!(__tmp_17, {
                temporary!(__tmp_18 = Rc::new(RefCell::new(0)));
                make_shared_13(
                    __tmp_17.as_pointer(),
                    RvalueRef::bind(__tmp_18.as_pointer()),
                )
            })),
        )
    });
    {
        object!(mut threads, CxxVector<std_thread>, |threads| {
            CxxVector::construct(threads, ())
        });
        {
            let mut t: i32 = 0;
            'loop_: while t < 4 {
                'for_body: {
                    CxxVector::emplace_back( &mut threads  , (<RvalueRef<FnPtr<fn()> >>::bind((Rc::new(RefCell::new(lambda! ( { let shared : Ptr< std_atomic_std_shared_ptr_A__ > = shared .as_pointer() ;
} , | | { { let mut i : i32 = 0 ;
;
;
'loop_: while   i < 300   { 'for_body: { object!(old,  std_shared_ptr_A_  , |old| ( { std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::load ( LvalueRef::bind(field_ptr!(shared , __base) ) , old.clone() , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , ) } ) ); ;
;
'loop_: while { temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { let __object = field_ptr!(shared , __base) ; temporary!(__tmp_19,   { temporary!(__tmp_20 = Rc::new(RefCell::new(  field!(  { std_shared_ptr_A_ :: operator_arrow ( LvalueRef::bind(old .as_pointer() ) , ) }   , value).read() + 1   ))); make_shared_13 ( __tmp_19.as_pointer() , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) }   ); std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::compare_exchange_weak_13 ( LvalueRef::bind(__object) , LvalueRef ::bind ( old .as_pointer() ) , ParameterObject::bind(__tmp_19.as_pointer()) , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , ) }   ) } { } } i . postfix_inc () ;
} } } ) ))).as_pointer() ),OverloadMarker::<1>,)) ;
                }
                t.postfix_inc();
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
    }
    {
        temporary!(__tmp_21: Value<std_shared_ptr_A_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            field!(
                {
                    std_shared_ptr_A_::operator_arrow(LvalueRef::bind(temporary!(__tmp_21, {
                        std___cpp2rust_atomic_smart_pointer_std_shared_ptr_A__::load(
                            LvalueRef::bind(field_ptr!(shared.as_pointer(), __base)),
                            __tmp_21.as_pointer(),
                            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                        )
                    })))
                },
                value
            )
            .read(),
            {
                std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
                    LvalueRef::bind(field_ptr!(
                        field_ptr!(count_19.with(|v| v.as_pointer()), __base),
                        __base
                    )),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }
        )
    };
    std_atomic_std_shared_ptr_A__::operator_assign_7(
        LvalueRef::bind(shared.as_pointer()),
        Ptr::<()>::null().to_any(),
    );
    printf!(b"%d\n", {
        std___cpp2rust_atomic_scalar_int__std___cpp2rust_atomic_object_int__::load(
            LvalueRef::bind(field_ptr!(
                field_ptr!(count_19.with(|v| v.as_pointer()), __base),
                __base
            )),
            memory_order_seq_cst_0.with(|rc| *rc.borrow()),
        )
    });
    0
}
pub fn distance_between_21(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_22(
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_22,
                Constructor::construct(
                    __tmp_22.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_23,
                Constructor::construct(
                    __tmp_23.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_21(
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn vector_reserve_range_23(
    self_: LvalueRef<CxxVector<std_weak_ptr_A_>>,
    first: LvalueRef<Const<RandomAccessIterator<std_shared_ptr_A_>>>,
    last: LvalueRef<Const<RandomAccessIterator<std_shared_ptr_A_>>>,
    _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_pointer();
    let first = first.const_cast();
    let last = last.const_cast();
    let _a3: Value<ForwardIteratorTag> = Rc::new(RefCell::new(_a3));
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<std_shared_ptr_A_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::reserve(
            ((self_).clone()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_24,
                    Constructor::construct(
                        __tmp_24.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_25,
                    Constructor::construct(
                        __tmp_25.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                distance_22(
                    ParameterObject::bind(__tmp_24.as_pointer()),
                    ParameterObject::bind(__tmp_25.as_pointer()),
                )
            }) as usize,
        )
    };
}
pub fn vector_construct_values_20(
    __return: Ptr<CxxVector<std_weak_ptr_A_>>,
    first: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    last: ParameterObject<RandomAccessIterator<std_shared_ptr_A_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_weak_ptr_A_>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let allocator = allocator.const_cast();
    object!(result, CxxVector<std_weak_ptr_A_>, |result| {
        CxxVector::construct(result.clone(), (((allocator).clone()).bind_lvalue_const(),))
    });
    {
        vector_reserve_range_23(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind((first).clone()),
            LvalueRef::bind((last).clone()),
            ForwardIteratorTag,
        )
    };
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            CxxVector::emplace_back(
                (result.as_pointer()).bind_lvalue(),
                (<LvalueRef<std_shared_ptr_A_>>::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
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
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for std_thread
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_thread::constructor_2_2(__p.clone(), RvalueRef::bind((args).clone()));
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
impl Constructor<(LvalueRef<std_shared_ptr_A_>,)> for std_weak_ptr_A_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<std_shared_ptr_A_>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_weak_ptr_A_::constructor_4_1(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_A_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_A_::constructor_12(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_weak_ptr_A_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_weak_ptr_A_::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<std_shared_ptr_A_>,), OrphanRuleMarker>
    for std_weak_ptr_A_
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<std_shared_ptr_A_>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_weak_ptr_A_::constructor_4_1(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_A_ {}
libcc2rs::foreign_struct!(std_is_array_A_);
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_weak_ptr_A_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_A_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_A_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_A_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_seq_cst_0.with(|_| ());
    let _ = count_19.with(|_| ());
}
