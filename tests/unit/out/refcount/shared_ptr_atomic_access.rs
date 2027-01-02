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
#[byte_size(16)]
pub struct std_atomic_std_weak_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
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
#[byte_size(16)]
pub struct std_atomic_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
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
impl std_shared_ptr_int_ {
    pub fn constructor_14_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        if { std_weak_ptr_int_::expired(LvalueRef::bind((other).clone())) } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_bad_weak_ptr as ZeroInitialization>::zero_init());
                    std_bad_weak_ptr::constructor_1(__p.clone());
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        ({ std___control_block::acquire(field!(this, block_).cloned()) });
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
            field!(field!(this, block_).cloned(), uses).read()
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
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_weak_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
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
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            field!(field!(this, block_).cloned(), uses).read()
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_weak_ptr_int_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64;
    }
    pub fn lock(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_int_>) {
        let this = this.const_cast();
        if { std_weak_ptr_int_::expired(LvalueRef::bind(this.clone())) } {
            (__return.clone()).write(<std_shared_ptr_int_>::default());
        } else {
            std_shared_ptr_int_::constructor_14_2(
                __return.clone(),
                LvalueRef::bind((this).clone()),
            );
        };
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
impl MoveAssignable for std_weak_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_weak_ptr_int_>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_4: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_weak_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_4,
                        std_weak_ptr_int_::constructor_5(
                            __tmp_4.as_pointer(),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_weak_ptr {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_weak_ptr {
    fn delete_virtual(__p: Ptr<std_bad_weak_ptr>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_weak_ptr");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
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
            field!(block, uses).write(field!(block, uses).read() + 1_i64);
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write(field!(block, uses).read() - 1_i64);
            if field!(block, uses).read() == 0_i64 {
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
            field!(block, weak_uses).write(field!(block, weak_uses).read() + 1_i64);
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write(field!(block, weak_uses).read() - 1_i64);
            if field!(block, weak_uses).read() == 0_i64 {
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
impl std_shared_ptr_int_ {}
impl std_weak_ptr_int_ {}
pub fn make_shared_1(__return: Ptr<std_shared_ptr_int_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<i32> = Ptr::alloc(args.read());
    std_shared_ptr_int_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn operator_eq_2(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_shared_ptr_int_::get(LvalueRef::bind((a).clone())) } } == {
        { std_shared_ptr_int_::get(LvalueRef::bind((b).clone())) }
    };
}
pub fn atomic_is_lock_free_3(mut _a0: Ptr<std_shared_ptr_int_>) -> bool {
    return false;
}
pub fn atomic_load_4(__return: Ptr<std_shared_ptr_int_>, mut p: Ptr<std_shared_ptr_int_>) {
    std_shared_ptr_int_::constructor_10(__return.clone(), LvalueRef::bind((p).clone()));
    return;
}
pub fn atomic_store_5(
    mut p: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_pointer();
    {
        std_shared_ptr_int_::swap(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind((value).clone()),
        )
    };
}
pub fn atomic_exchange_6(
    __return: Ptr<std_shared_ptr_int_>,
    mut p: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_pointer();
    {
        std_shared_ptr_int_::swap(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind((value).clone()),
        )
    };
    std_shared_ptr_int_::constructor_12(__return.clone(), RvalueRef::bind((value).clone()));
    return;
}
pub fn atomic_compare_exchange_strong_7(
    mut p: Ptr<std_shared_ptr_int_>,
    mut expected: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
) -> bool {
    let value = value.as_pointer();
    if ({
        operator_eq_2(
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
        assign!(*p = RvalueRef(value));
        return true;
    }
    assign!(*expected = *p);
    return false;
}
pub fn atomic_compare_exchange_weak_explicit_8(
    mut p: Ptr<std_shared_ptr_int_>,
    mut expected: Ptr<std_shared_ptr_int_>,
    value: ParameterObject<std_shared_ptr_int_>,
    mut _a3: std_memory_order,
    mut _a4: std_memory_order,
) -> bool {
    let value = value.as_pointer();
    return {
        temporary!(__tmp_5: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_5,
                std_shared_ptr_int_::constructor_12(
                    __tmp_5.as_pointer(),
                    RvalueRef::bind((value).clone())
                )
            );
            atomic_compare_exchange_strong_7(
                p,
                expected,
                ParameterObject::bind(__tmp_5.as_pointer()),
            )
        }
    };
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(16)]
pub struct std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    value_: std_weak_ptr_int_,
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
        assign!(*field_ptr!(this, value_) = RvalueRef(value));
    }
    pub fn load(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_weak_ptr_int_>,
        mut _a0: std_memory_order,
    ) {
        let this = this.const_cast();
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
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(16)]
pub struct std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    value_: std_shared_ptr_int_,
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
        if {
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__holds(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((expected).clone()),
            )
        } {
            assign!(*field_ptr!(this, value_) = RvalueRef(value));
            return true;
        }
        assign!(expected = *field_ptr!(this, value_));
        return false;
    }
    fn __holds(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_shared_ptr_int_>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind(field_ptr!(this, value_)),
                LvalueRef::bind((other).clone()),
            )
        })) && (!({
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(field_ptr!(this, value_)),
            )
        })) && ({
            {
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__pointer_18_int(
                    LvalueRef::bind(field_ptr!(this, value_)),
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
            }
        }
    }
}
pub fn functions_11() {
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new(3)));
            make_shared_1(p.clone(), RvalueRef::bind(__tmp_6.as_pointer()))
        }
    });
    object!(q, std_shared_ptr_int_, |q| ({
        atomic_load_4(q.clone(), p.as_pointer())
    }));
    {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_7, {
                temporary!(__tmp_8 = Rc::new(RefCell::new(4)));
                make_shared_1(__tmp_7.as_pointer(), RvalueRef::bind(__tmp_8.as_pointer()))
            });
            atomic_store_5(p.as_pointer(), ParameterObject::bind(__tmp_7.as_pointer()))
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
                atomic_compare_exchange_strong_7(
                    p.as_pointer(),
                    e.as_pointer(),
                    ParameterObject::bind(__tmp_9.as_pointer()),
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
        temporary!(__tmp_10: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_10,
                    std_shared_ptr_int_::constructor_10(
                        __tmp_10.as_pointer(),
                        LvalueRef::bind(q.as_pointer())
                    )
                );
                atomic_compare_exchange_weak_explicit_8(
                    p.as_pointer(),
                    e.as_pointer(),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                    memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                std_shared_ptr_int_::operator_deref(LvalueRef::bind(temporary!(__tmp_11, {
                    temporary!(__tmp_12, {
                        temporary!(__tmp_13 = Rc::new(RefCell::new(9)));
                        make_shared_1(
                            __tmp_12.as_pointer(),
                            RvalueRef::bind(__tmp_13.as_pointer()),
                        )
                    });
                    atomic_exchange_6(
                        __tmp_11.as_pointer(),
                        p.as_pointer(),
                        ParameterObject::bind(__tmp_12.as_pointer()),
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
        ({ atomic_is_lock_free_3(p.as_pointer(),) }) as i32
    );
}
pub fn objects_12() {
    let w: Value<std_atomic_std_weak_ptr_int__> =
        Rc::new(RefCell::new(<std_atomic_std_weak_ptr_int__>::default()));
    let _dtor_w = DestroyGuard::new(&w);
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
            make_shared_1(p.clone(), RvalueRef::bind(__tmp_14.as_pointer()))
        }
    });
    {
        temporary!(__tmp_15: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(w.as_pointer(), __base);
            temporary!(
                __tmp_15,
                std_weak_ptr_int_::constructor_4_1(
                    __tmp_15.as_pointer(),
                    LvalueRef::bind(p.as_pointer())
                )
            );
            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::store(
                LvalueRef::bind(__object),
                ParameterObject::bind(__tmp_15.as_pointer()),
                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
            )
        }
    };
    {
        temporary!(__tmp_17: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                std_shared_ptr_int_::operator_deref(LvalueRef::bind(temporary!(__tmp_16, {
                    std_weak_ptr_int_::lock(
                        LvalueRef::bind(temporary!(__tmp_17, {
                            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::load(
                                LvalueRef::bind(field_ptr!(w.as_pointer(), __base)),
                                __tmp_17.as_pointer(),
                                memory_order_seq_cst_0.with(|rc| *rc.borrow()),
                            )
                        })),
                        __tmp_16.as_pointer(),
                    )
                })))
            })
            .as_pointer()
            .read()
        )
    };
    object!(s, std_atomic_std_shared_ptr_int__, |s| {
        temporary!(__tmp_18: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_atomic_std_shared_ptr_int__::constructor_3(
            s.clone(),
            ParameterObject::bind(temporary!(
                __tmp_18,
                std_shared_ptr_int_::constructor_10(
                    __tmp_18.as_pointer(),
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
        temporary!(__tmp_19: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %ld\n",
            ({
                let __object = field_ptr!(s.as_pointer(), __base);
                temporary!(
                    __tmp_19,
                    std_shared_ptr_int_::constructor_2(
                        __tmp_19.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::compare_exchange_strong_11(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(e.as_pointer()),
                    ParameterObject::bind(__tmp_19.as_pointer()),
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
        functions_11()
    };
    {
        objects_12()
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
impl CopyAssignable for std_weak_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_seq_cst_0.with(|_| ());
}
