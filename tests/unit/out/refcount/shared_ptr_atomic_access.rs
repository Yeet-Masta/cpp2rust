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
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_atomic_std_weak_ptr_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__,
}
impl std_atomic_std_weak_ptr_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_atomic_std_weak_ptr_int__ {
    fn default() -> Self {
        {
            std_atomic_std_weak_ptr_int__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__>::default(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_atomic_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__,
}
impl std_atomic_std_shared_ptr_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, value: ParameterObject<std_shared_ptr_int_>) {
        let value = value.as_pointer();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_0,
                    std_shared_ptr_int_::constructor_12(
                        __tmp_0.as_pointer(),
                        RvalueRef::bind((value).clone())
                    )
                )),
            )
        };
    }
}
impl Default for std_atomic_std_shared_ptr_int__ {
    fn default() -> Self {
        {
            std_atomic_std_shared_ptr_int__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__>::default(),
            }
        }
    }
}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
impl std_shared_ptr_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_int_::__new_block_40_int((p).clone(), FalseType) });
        {
            std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<i32>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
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
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn owner_before_36_int(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            temporary!(__tmp_1: Value<std_less_std___control_block_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_1 =
                            Rc::new(RefCell::new(<std_less_std___control_block_ptr_>::default()))
                    )),
                    LvalueRef::bind(field_ptr!(this, block_)),
                    LvalueRef::bind(field_ptr!(other, block_)),
                )
            }
        };
    }
    fn __new_block_40_int(mut p: Ptr<i32>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_int_ as ZeroInitialization>::zero_init());
                    std___pointer_block_int_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_10(
                            __tmp_2.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_3: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_3,
                        std_shared_ptr_int_::constructor_12(
                            __tmp_3.as_pointer(),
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
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_int_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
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
pub struct std_weak_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_int_>) {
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
    pub fn lock(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_int_>) {
        let this = this.const_cast();
        let result: Ptr<std_shared_ptr_int_> = __return.clone();
        __return.write(<std_shared_ptr_int_>::default());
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
impl Destructible for std_weak_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        {
            std_weak_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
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
pub struct std___pointer_block_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_int_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                    std___pointer_block_int_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_int_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pointer_).cloned().delete();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_int_ {}
impl std_weak_ptr_int_ {}
pub fn make_shared_2(__return: Ptr<std_shared_ptr_int_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<i32> = Ptr::alloc(args.read());
    std_shared_ptr_int_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_shared_ptr_int_::get(LvalueRef::bind((a).clone())) } } == {
        { std_shared_ptr_int_::get(LvalueRef::bind((b).clone())) }
    };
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
pub fn __cpp2rust_shared_ptr_lock_4() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_5.with(|v| v.as_pointer()));
}
pub fn atomic_is_lock_free_6(mut _a0: Ptr<std_shared_ptr_int_>) -> bool {
    return false;
}
pub fn atomic_load_7(__return: Ptr<std_shared_ptr_int_>, mut p: Ptr<std_shared_ptr_int_>) {
    object!(
        lock,
        std___cpp2rust_lock::constructor_1(LvalueRef::bind(
            ({ __cpp2rust_shared_ptr_lock_4() }).as_pointer()
        ))
    );
    std_shared_ptr_int_::constructor_10(__return.clone(), LvalueRef::bind((p).clone()));
    return;
}
pub fn atomic_store_8(
    mut p: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_pointer();
    object!(
        lock,
        std___cpp2rust_lock::constructor_1(LvalueRef::bind(
            ({ __cpp2rust_shared_ptr_lock_4() }).as_pointer()
        ))
    );
    {
        std_shared_ptr_int_::swap(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind((value).clone()),
        )
    };
}
pub fn atomic_exchange_9(
    __return: Ptr<std_shared_ptr_int_>,
    mut p: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_pointer();
    {
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_shared_ptr_lock_4() }).as_pointer()
            ))
        );
        {
            std_shared_ptr_int_::swap(
                LvalueRef::bind((p).clone()),
                LvalueRef::bind((value).clone()),
            )
        };
    }
    std_shared_ptr_int_::constructor_12(__return.clone(), RvalueRef::bind((value).clone()));
    return;
}
pub fn atomic_compare_exchange_strong_10(
    mut p: Ptr<std_shared_ptr_int_>,
    mut expected: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) -> bool {
    let value = value.as_pointer();
    let found: Value<std_shared_ptr_int_> = Rc::new(RefCell::new(<std_shared_ptr_int_>::default()));
    let _dtor_found = DestroyGuard::new(&found);
    {
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_shared_ptr_lock_4() }).as_pointer()
            ))
        );
        if ({
            operator_eq_3(
                LvalueRef::bind((p).clone()),
                LvalueRef::bind((expected).clone()),
            )
        }) && (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((p).clone()),
                LvalueRef::bind((expected).clone()),
            )
        })) && (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((expected).clone()),
                LvalueRef::bind((p).clone()),
            )
        })) {
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind((p).clone()),
                    LvalueRef::bind((value).clone()),
                )
            };
            return true;
        }
        assign!(found = *p);
    }
    assign!(*expected = RvalueRef(found));
    return false;
}
pub fn atomic_compare_exchange_weak_explicit_11(
    mut p: Ptr<std_shared_ptr_int_>,
    mut expected: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
    mut _a3: std_memory_order,
    mut _a4: std_memory_order,
) -> bool {
    let value = value.as_pointer();
    return {
        temporary!(__tmp_4: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_4,
                std_shared_ptr_int_::constructor_12(
                    __tmp_4.as_pointer(),
                    RvalueRef::bind((value).clone())
                )
            );
            atomic_compare_exchange_strong_10(
                p,
                expected,
                ParameterObject::bind(__tmp_4.as_pointer()),
            )
        }
    };
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    value_: std_weak_ptr_int_,
    #[offset(16)]
    locked_: bool,
}
impl std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn store(
        this: LvalueRef<Self>,
        value: ParameterObject<std_weak_ptr_int_>,
        mut _a1: std_memory_order,
    ) {
        let value = value.as_pointer();
        let this = this.as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
        );
        {
            std_weak_ptr_int_::swap(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn load(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_weak_ptr_int_>,
        mut _a0: std_memory_order,
    ) {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
        );
        std_weak_ptr_int_::constructor_2(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, value_)),
        );
        return;
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
                value_: <std_weak_ptr_int_>::default(),
                locked_: false,
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    value_: std_shared_ptr_int_,
    #[offset(16)]
    locked_: bool,
}
impl std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: ParameterObject<std_shared_ptr_int_>) {
        let value = value.as_pointer();
        std_shared_ptr_int_::constructor_12(
            field_ptr!(this, value_),
            RvalueRef::bind((value).clone()),
        );
        field!(this, locked_).write(false);
    }
    pub fn compare_exchange_strong_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_int_>,
        value: ParameterObject<std_shared_ptr_int_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_pointer();
        let this = this.as_pointer();
        let expected = expected.as_pointer();
        let found: Value<std_shared_ptr_int_> =
            Rc::new(RefCell::new(<std_shared_ptr_int_>::default()));
        let _dtor_found = DestroyGuard::new(&found);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(field_ptr!(this, locked_)))
            );
            if {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__holds(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    LvalueRef::bind((expected).clone()),
                )
            } {
                {
                    std_shared_ptr_int_::swap(
                        LvalueRef::bind(found.as_pointer()),
                        LvalueRef::bind(field_ptr!(this, value_)),
                    )
                };
                {
                    std_shared_ptr_int_::swap(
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
    fn __holds(
        value: LvalueRef<Const<std_shared_ptr_int_>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let value = value.const_cast();
        let other = other.const_cast();
        return (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind((other).clone()),
            )
        })) && (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((other).clone()),
                LvalueRef::bind((value).clone()),
            )
        })) && ({
            {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__pointer_18_int(
                    LvalueRef::bind((value).clone()),
                )
            }
        } == {
            {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__pointer_18_int(
                    LvalueRef::bind((other).clone()),
                )
            }
        });
    }
    fn __pointer_18_int(p: LvalueRef<Const<std_shared_ptr_int_>>) -> AnyPtr {
        let p = p.const_cast();
        return ({ std_shared_ptr_int_::get(LvalueRef::bind((p).clone())) }).to_any();
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
                value_: <std_shared_ptr_int_>::default(),
                locked_: false,
            }
        }
    }
}
thread_local!(
    static locked_5: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn functions_14() {
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
            make_shared_2(p.clone(), RvalueRef::bind(__tmp_5.as_pointer()))
        }
    });
    object!(q, std_shared_ptr_int_, |q| ({
        atomic_load_7(q.clone(), p.as_pointer())
    }));
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6, {
                temporary!(__tmp_7 = Rc::new(RefCell::new(4)));
                make_shared_2(__tmp_6.as_pointer(), RvalueRef::bind(__tmp_7.as_pointer()))
            });
            atomic_store_8(p.as_pointer(), ParameterObject::bind(__tmp_6.as_pointer()))
        }
    };
    printf!(
        b"%d %d\n",
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(q.as_pointer()),) })
            .as_pointer()
            .read(),
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(p.as_pointer()),) })
            .as_pointer()
            .read()
    );
    object!(
        e,
        std_shared_ptr_int_::constructor_10(LvalueRef::bind(q.as_pointer()))
    );
    {
        temporary!(__tmp_8: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_8,
                    std_shared_ptr_int_::constructor_10(
                        __tmp_8.as_pointer(),
                        LvalueRef::bind(q.as_pointer())
                    )
                );
                atomic_compare_exchange_strong_10(
                    p.as_pointer(),
                    e.as_pointer(),
                    ParameterObject::bind(__tmp_8.as_pointer()),
                )
            }) as i32
        )
    };
    printf!(
        b"%d\n",
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(e.as_pointer()),) })
            .as_pointer()
            .read()
    );
    assign!(e = p);
    {
        temporary!(__tmp_9: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_9,
                    std_shared_ptr_int_::constructor_10(
                        __tmp_9.as_pointer(),
                        LvalueRef::bind(q.as_pointer())
                    )
                );
                atomic_compare_exchange_weak_explicit_11(
                    p.as_pointer(),
                    e.as_pointer(),
                    ParameterObject::bind(__tmp_9.as_pointer()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                std_shared_ptr_int_::operator_deref(LvalueRef::bind(temporary!(__tmp_10, {
                    temporary!(__tmp_11, {
                        temporary!(__tmp_12 = Rc::new(RefCell::new(9)));
                        make_shared_2(
                            __tmp_11.as_pointer(),
                            RvalueRef::bind(__tmp_12.as_pointer()),
                        )
                    });
                    atomic_exchange_9(
                        __tmp_10.as_pointer(),
                        p.as_pointer(),
                        ParameterObject::bind(__tmp_11.as_pointer()),
                    )
                })))
            })
            .as_pointer()
            .read()
        )
    };
    printf!(
        b"%d %d\n",
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(p.as_pointer()),) })
            .as_pointer()
            .read(),
        ({ atomic_is_lock_free_6(p.as_pointer(),) }) as i32
    );
}
pub fn objects_15() {
    let w: Value<std_atomic_std_weak_ptr_int__> =
        Rc::new(RefCell::new(<std_atomic_std_weak_ptr_int__>::default()));
    let _dtor_w = DestroyGuard::new(&w);
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13 = Rc::new(RefCell::new(3)));
            make_shared_2(p.clone(), RvalueRef::bind(__tmp_13.as_pointer()))
        }
    });
    {
        temporary!(__tmp_14: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(w.as_pointer(), __base);
            temporary!(
                __tmp_14,
                std_weak_ptr_int_::constructor_4_1(
                    __tmp_14.as_pointer(),
                    LvalueRef::bind(p.as_pointer())
                )
            );
            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::store(
                LvalueRef::bind(__object),
                ParameterObject::bind(__tmp_14.as_pointer()),
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
            )
        }
    };
    {
        temporary!(__tmp_16: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                std_shared_ptr_int_::operator_deref(LvalueRef::bind(temporary!(__tmp_15, {
                    std_weak_ptr_int_::lock(
                        LvalueRef::bind(temporary!(__tmp_16, {
                            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::load(
                                LvalueRef::bind(field_ptr!(w.as_pointer(), __base)),
                                __tmp_16.as_pointer(),
                                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                            )
                        })),
                        __tmp_15.as_pointer(),
                    )
                })))
            })
            .as_pointer()
            .read()
        )
    };
    object!(s, std_atomic_std_shared_ptr_int__, |s| {
        temporary!(__tmp_17: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_atomic_std_shared_ptr_int__::constructor_3(
            s.clone(),
            ParameterObject::bind(temporary!(
                __tmp_17,
                std_shared_ptr_int_::constructor_10(
                    __tmp_17.as_pointer(),
                    LvalueRef::bind(p.as_pointer())
                )
            )),
        )
    });
    object!(
        e,
        std_shared_ptr_int_::constructor_10(LvalueRef::bind(p.as_pointer()))
    );
    {
        temporary!(__tmp_18: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %ld\n",
            ({
                let __object = field_ptr!(s.as_pointer(), __base);
                temporary!(
                    __tmp_18,
                    std_shared_ptr_int_::constructor_2(
                        __tmp_18.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::compare_exchange_strong_11(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(e.as_pointer()),
                    ParameterObject::bind(__tmp_18.as_pointer()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }) as i32,
            { std_shared_ptr_int_::use_count(LvalueRef::bind(p.as_pointer()),) }
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        functions_14()
    };
    {
        objects_15()
    };
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_int_ {}
libcc2rs::foreign_struct!(std_is_array_int_);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_weak_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_seq_cst_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
}
