extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
impl std_shared_ptr_Value_ {
    pub fn constructor_13_1(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Standard_int__>) {
        let other = other.as_pointer();
        field!(this, pointer_)
            .write((field!(other, pointer_).cloned()).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Standard_int_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
impl std_shared_ptr_Value_ {
    pub fn constructor_14_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Value_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        if !({ std___control_block::acquire_used(field!(this, block_).cloned()) }) {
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
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Value_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Value_ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Value_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
}
impl Destructible for std_shared_ptr_Value_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Value_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_Value_ {}
impl std_shared_ptr_Standard_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Standard_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write({
            std_shared_ptr_Standard_int__::__new_block_40_struct_Standard_int_(
                (p).clone(),
                FalseType,
            )
        });
        {
            std_shared_ptr_Standard_int__::__share_this_44_struct_Standard_int_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_shared_ptr_Standard_int__ {
    pub fn constructor_8_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
        mut p: Ptr<Standard_int_>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Standard_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Standard_int_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Standard_int__ {
    fn __new_block_40_struct_Standard_int_(
        mut p: Ptr<Standard_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(32usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_Standard_int__ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_Standard_int__::constructor_1(__p.clone(), (p).clone());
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
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_struct_Standard_int__class_std_enable_shared_from_this_struct_Value_(
        this: LvalueRef<Self>,
        mut p: Ptr<Standard_int_>,
        _a1: FalseType,
        mut _a2: i32,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        let mut base: Ptr<std_enable_shared_from_this_Value_> = {
            __shared_from_this_base_0(
                (p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            )
        };
        if !((base).is_null()) {
            {
                temporary!(__tmp_0: Value<std_shared_ptr_Standard_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = (base).clone();
                    temporary!(
                        __tmp_0,
                        std_shared_ptr_Standard_int__::constructor_8_2(
                            __tmp_0.as_pointer(),
                            LvalueRef::bind((this).clone()),
                            (p).clone()
                        )
                    );
                    std_enable_shared_from_this_Value_::__share_5_struct_Standard_int_(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_0.as_pointer()),
                    )
                }
            };
        }
    }
    fn __share_this_44_struct_Standard_int_(this: LvalueRef<Self>, mut p: Ptr<Standard_int_>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Standard_int__::__share_42_struct_Standard_int__class_std_enable_shared_from_this_struct_Value_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0 , )
        };
    }
}
impl Destructible for std_shared_ptr_Standard_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_weak_ptr_Value_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_)
            .write((field!(other, pointer_).cloned()).map_non_null(|__p| field_ptr!(__p, __base)));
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
pub struct std_weak_ptr_Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Value_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_Value_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Value_>) {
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
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_weak_ptr_Value_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64;
    }
    pub fn operator_assign_10_struct_Standard_int__void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) -> LvalueRef<std_weak_ptr_Value_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_1: Value<std_weak_ptr_Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_weak_ptr_Value_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_weak_ptr_Value_::constructor_4_1(
                            __tmp_1.as_pointer(),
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
impl Destructible for std_weak_ptr_Value_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl Default for std_weak_ptr_Value_ {
    fn default() -> Self {
        {
            std_weak_ptr_Value_ {
                pointer_: Ptr::<Value_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_const_Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Value_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_const_Value_ {}
pub fn __shared_from_this_base_0(
    mut base: Ptr<std_enable_shared_from_this_Value_>,
) -> Ptr<std_enable_shared_from_this_Value_> {
    return base;
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct std_enable_shared_from_this_Value_ {
    #[offset(0)]
    #[byte_size(16)]
    weak_this_: std_weak_ptr_Value_,
}
impl std_enable_shared_from_this_Value_ {
    pub fn shared_from_this_1(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Value_>) {
        let this = this.as_pointer();
        std_shared_ptr_Value_::constructor_14_2(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, weak_this_)),
        );
        return;
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_enable_shared_from_this_Value_>>) {
        let _a0 = _a0.const_cast();
        field!(this, weak_this_).write(<std_weak_ptr_Value_>::default());
    }
    pub fn __share_5_struct_Standard_int_(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Standard_int__>>,
    ) {
        let this = this.const_cast();
        let p = p.const_cast();
        if { std_weak_ptr_Value_::expired(LvalueRef::bind(field_ptr!(this, weak_this_))) } {
            std_weak_ptr_Value_::operator_assign_10_struct_Standard_int__void(
                LvalueRef::bind(field_ptr!(this, weak_this_)),
                LvalueRef::bind((p).clone()),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Value_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Value_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Value_> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_enable_shared_from_this_Value_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, weak_this_)));
    }
}
impl Default for std_enable_shared_from_this_Value_ {
    fn default() -> Self {
        {
            std_enable_shared_from_this_Value_ {
                weak_this_: <std_weak_ptr_Value_>::default(),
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
pub struct std___pointer_block_Standard_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Standard_int_>,
}
impl std___pointer_block_Standard_int__ {
    const __VTABLE_0: std___control_block_VTable =
        std___control_block_VTable {
            __type: TypeInfo::of::<std___pointer_block_Standard_int__>(
                c"St15__pointer_blockI8StandardIiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___pointer_block_Standard_int__>(
                    offset_of_field!(std___pointer_block_Standard_int__, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___pointer_block_Standard_int__>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___pointer_block_Standard_int__>(
                    offset_of_field!(std___pointer_block_Standard_int__, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___pointer_block_Standard_int__>(
                    offset_of_field!(std___pointer_block_Standard_int__, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            dispose: |__this| {
                std___pointer_block_Standard_int__::dispose(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___pointer_block_Standard_int__>(
                        offset_of_field!(std___pointer_block_Standard_int__, __base),
                    ),
                ))
            },
            deleter: |__this, __a0| {
                std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
            },
        };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Standard_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Standard_int__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Standard_int__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Standard_int__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Standard_int__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Standard_int__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Standard_int_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_Standard_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Standard_int__>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Standard_int__::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Value_ {}
impl std_shared_ptr_Value_ {}
impl std_shared_ptr_Standard_int__ {}
impl std_shared_ptr_Standard_int__ {}
impl std_weak_ptr_Value_ {}
pub fn make_shared_1(__return: Ptr<std_shared_ptr_Standard_int__>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<Standard_int_> = {
        let __p = Ptr::alloc(<Standard_int_ as ZeroInitialization>::zero_init());
        Standard_int_::constructor_2(__p.clone(), args.read());
        __p
    };
    std_shared_ptr_Standard_int__::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_2(
    __return: Ptr<std_shared_ptr_Standard_int__>,
    args: LvalueRef<Const<Standard_int_>>,
) {
    let args = args.const_cast();
    let mut p: Ptr<Standard_int_> = {
        let __p = Ptr::alloc(<Standard_int_ as ZeroInitialization>::zero_init());
        Standard_int_::constructor_3(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
    std_shared_ptr_Standard_int__::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Value_ {
    #[offset(8)]
    #[byte_size(16)]
    pub __base: std_enable_shared_from_this_Value_,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Value__VTable>,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Value_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Value_>),
    pub __destroy: fn(Ptr<Value_>),
    pub clone: fn(LvalueRef<Const<Value_>>, Ptr<std_shared_ptr_Value_>),
    pub get: fn(LvalueRef<Const<Value_>>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this, __a0| pure_virtual_call(),
        get: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<Value_>>, __a0: Ptr<std_shared_ptr_Value_>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this, __a0)
    }
    pub fn get_virtual(this: LvalueRef<Const<Value_>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Value_ {
    fn delete_virtual(__p: Ptr<Value_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Value_ {
    fn destroy_virtual(this: LvalueRef<Value_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Value_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.const_cast();
        std_enable_shared_from_this_Value_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_enable_shared_from_this_Value_>::default());
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Standard_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: Value_,
    #[offset(24)]
    pub value: i32,
}
impl Standard_int_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Standard_int_>(c"8StandardIiE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<Standard_int_>(offset_of_field!(Standard_int_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Standard_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<Standard_int_>(offset_of_field!(Standard_int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<Standard_int_>(offset_of_field!(Standard_int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| {
            Standard_int_::clone(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Standard_int_>(offset_of_field!(Standard_int_, __base)),
                ),
                __a0,
            )
        },
        get: |__this| {
            Standard_int_::get(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Standard_int_>(offset_of_field!(Standard_int_, __base)),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<Standard_int_>>, __a0: Ptr<std_shared_ptr_Value_>) {
        Value_::clone_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn get_virtual(this: LvalueRef<Const<Standard_int_>>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Standard_int_ {
    fn delete_virtual(__p: Ptr<Standard_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Standard_int_ {
    fn destroy_virtual(this: LvalueRef<Standard_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Standard_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        Value_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        field!(this, value).write(0_i32);
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        Value_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        field!(this, value).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Standard_int_>>) {
        let other = other.const_cast();
        Value_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Standard_int_::__VTABLE_0));
        field!(this, value).write(0_i32);
        field!(this, value).write(field!(other, value).read() + 1);
    }
    pub fn clone(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_Value_>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_Standard_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_Value_::constructor_13_1(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_2, {
                    make_shared_2(__tmp_2.as_pointer(), LvalueRef::bind((this).clone()))
                })),
            )
        };
        return;
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_shared_ptr_Value_, |a| {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std_shared_ptr_Standard_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_shared_ptr_Value_::constructor_13_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_3, {
                temporary!(__tmp_4 = Rc::new(RefCell::new(4)));
                make_shared_1(__tmp_3.as_pointer(), RvalueRef::bind(__tmp_4.as_pointer()))
            })),
        )
    });
    object!(b, std_shared_ptr_Value_, |b| ({
        Value_::clone_virtual(
            LvalueRef::bind({
                std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(a.as_pointer()))
            }),
            b.clone(),
        )
    }));
    object!(c, std_shared_ptr_Value_, |c| ({
        std_enable_shared_from_this_Value_::shared_from_this_1(
            LvalueRef::bind(field_ptr!(
                { std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(b.as_pointer()),) },
                __base
            )),
            c.clone(),
        )
    }));
    printf!(
        b"%d %d %ld\n",
        {
            Value_::get_virtual(LvalueRef::bind({
                std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(a.as_pointer()))
            }))
        },
        {
            Value_::get_virtual(LvalueRef::bind({
                std_shared_ptr_Value_::operator_arrow(LvalueRef::bind(c.as_pointer()))
            }))
        },
        { std_shared_ptr_Value_::use_count(LvalueRef::bind(b.as_pointer()),) }
    );
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Standard_int__ {}
libcc2rs::foreign_struct!(std_is_array_Standard_int__);
impl CopyAssignable for std_shared_ptr_Standard_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Standard_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Standard_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Standard_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Value_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Value_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Value_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_const_Value_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Value_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Value_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Value_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Value_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Value_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Value_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Value_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Value_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Value_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Value_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Value_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Value_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Value_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Value_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
