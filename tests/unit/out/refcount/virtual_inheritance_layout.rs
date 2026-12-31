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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
impl std_shared_ptr_Io_ {
    pub fn constructor_12_1(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_InOut_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(
            (other.with(|__s| __s.pointer_.clone()))
                .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        );
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<InOut>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
impl std_shared_ptr_Io_ {
    pub fn constructor_12_2(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_In_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(
            (other.with(|__s| __s.pointer_.clone()))
                .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        );
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<In>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Io_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Io>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Io_ {
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Io_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Io>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Io> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
}
impl Destructible for std_shared_ptr_Io_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_InOut_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<InOut>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({ std_shared_ptr_InOut_::__new_block_39_struct_InOut((p).clone(), FalseType) }),
        );
        ({
            std_shared_ptr_InOut_::__share_this_43_struct_InOut(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_InOut_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<InOut>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_InOut_ {
    fn __new_block_39_struct_InOut(mut p: Ptr<InOut>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_InOut_ as ZeroInitialization>::zero_init());
                    std___pointer_block_InOut_::constructor_1(__p.clone(), (p).clone());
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
                        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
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
    fn __share_42_struct_InOut_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<InOut>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_InOut(this: LvalueRef<Self>, mut p: Ptr<InOut>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_InOut_::__share_42_struct_InOut_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_InOut_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_In_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<In>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_In_::__new_block_39_struct_In((p).clone(), FalseType) }));
        ({
            std_shared_ptr_In_::__share_this_43_struct_In(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_In_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<In>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_In_ {
    fn __new_block_39_struct_In(mut p: Ptr<In>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_In_ as ZeroInitialization>::zero_init());
                    std___pointer_block_In_::constructor_1(__p.clone(), (p).clone());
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
                        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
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
    fn __share_42_struct_In_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<In>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_In(this: LvalueRef<Self>, mut p: Ptr<In>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_In_::__share_42_struct_In_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_In_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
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
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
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
pub struct std___pointer_block_InOut_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<InOut>,
}
impl std___pointer_block_InOut_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_InOut_>(c"St15__pointer_blockI5InOutE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_InOut_>(offset_of_field!(
                std___pointer_block_InOut_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_InOut_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_InOut_>(offset_of_field!(
                std___pointer_block_InOut_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_InOut_>(offset_of_field!(
                std___pointer_block_InOut_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_InOut_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_InOut_>(offset_of_field!(
                    std___pointer_block_InOut_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_InOut_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_InOut_ {
    fn upcast(__p: Ptr<std___pointer_block_InOut_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_InOut_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_InOut_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_InOut_>(offset_of_field!(
                std___pointer_block_InOut_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_InOut_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_InOut_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_InOut_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_InOut_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_InOut_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_InOut_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_InOut_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<InOut>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_InOut_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_InOut_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_InOut_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_In_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<In>,
}
impl std___pointer_block_In_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_In_>(c"St15__pointer_blockI2InE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_In_>(offset_of_field!(
                std___pointer_block_In_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_In_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_In_>(offset_of_field!(
                std___pointer_block_In_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_In_>(offset_of_field!(
                std___pointer_block_In_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_In_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_In_>(offset_of_field!(
                    std___pointer_block_In_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_In_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_In_ {
    fn upcast(__p: Ptr<std___pointer_block_In_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_In_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_In_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_In_>(offset_of_field!(
                std___pointer_block_In_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_In_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_In_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_In_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_In_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_In_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_In_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_In_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<In>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_In_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_In_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_In_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Io_ {}
impl std_shared_ptr_Io_ {}
impl std_shared_ptr_InOut_ {}
impl std_shared_ptr_In_ {}
pub fn make_shared_0(__return: Ptr<std_shared_ptr_InOut_>) {
    let mut p: Ptr<InOut> = {
        let __p = Ptr::alloc(<InOut as ZeroInitialization>::zero_init());
        InOut::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_InOut_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_1(__return: Ptr<std_shared_ptr_In_>) {
    let mut p: Ptr<In> = {
        let __p = Ptr::alloc(<In as ZeroInitialization>::zero_init());
        In::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_In_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Z {
    #[offset(0)]
    pub z: i32,
}
impl Z {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Z {
    fn default() -> Self {
        { Z { z: 9 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Z>,
    #[offset(8)]
    #[byte_size(4)]
    pub __vbase: VirtualBase<Z>,
    #[offset(12)]
    pub a: i32,
}
impl Upcast<Z> for A {
    fn upcast(__p: Ptr<A>) -> Ptr<Z> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<Z>::default());
        }
        field!(this, a).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()));
        }
        field!(this, a).write(_a0.with(|__s| __s.a));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<A>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref()),
            );
        }
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Z>,
    #[offset(8)]
    #[byte_size(4)]
    pub __vbase: VirtualBase<Z>,
    #[offset(16)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<A>,
    #[offset(24)]
    #[byte_size(16)]
    pub __vbase_1: VirtualBase<A>,
    #[offset(40)]
    pub b: i32,
}
impl Upcast<Z> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<Z> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
    }
}
impl B {
    pub fn self_(this: LvalueRef<Self>) -> LvalueRef<A> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.__vbase_ptr_1.clone()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<Z>::default());
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_1_base(this.clone().with(|__s| __s.__vbase_ptr_1.clone()), false);
        }
        field!(this, b).write(2);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()));
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_2_base(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                false,
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr_1.clone())),
            );
        }
        field!(this, b).write(_a0.with(|__s| __s.b));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref()),
            );
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_3_base(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                false,
                RvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr_1.clone() }),
            );
        }
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct C {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Z>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(4)]
    pub __vbase: VirtualBase<Z>,
    #[offset(16)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(32)]
    pub c: i32,
}
impl Upcast<Z> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<Z> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<C> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base)))
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<Z>::default());
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_1_base(field_ptr!(this, __base), false);
        field!(this, c).write(3);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()));
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, c).write(_a0.with(|__s| __s.c));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<C>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref()),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(136)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Z>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(4)]
    pub __vbase: VirtualBase<Z>,
    #[offset(16)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr_1: Ptr<A>,
    #[not_assigned]
    #[offset(24)]
    #[byte_size(16)]
    pub __vbase_1: VirtualBase<A>,
    #[offset(40)]
    #[byte_size(48)]
    pub __base: B,
    #[offset(88)]
    #[byte_size(40)]
    pub m: C,
    #[offset(128)]
    pub d: i32,
    #[offset(132)]
    pub end: i32,
}
impl Upcast<Z> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<Z> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<A> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr_1.clone()))
    }
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<Z>::default());
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_1_base(this.clone().with(|__s| __s.__vbase_ptr_1.clone()), false);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        B::constructor_1_base(field_ptr!(this, __base), false);
        C::constructor_1(field_ptr!(this, m));
        field!(this, d).write(4);
        field!(this, end).write(77);
    }
    pub fn constructor_2(this: Ptr<Self>, mut q: i32) {
        Self::constructor_2_base(this, true, q)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, mut q: i32) {
        D::constructor_1_base(this.clone(), __complete);
        field!(this.with(|__s| __s.__vbase_ptr.clone()), z).write(q);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()));
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_2_base(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                false,
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr_1.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        B::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        C::constructor_2(field_ptr!(this, m), LvalueRef::bind(field_ptr!(_a0, m)));
        field!(this, d).write(_a0.with(|__s| __s.d));
        field!(this, end).write(_a0.with(|__s| __s.end));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<D>) {
        Self::constructor_5_base(this, true, _a0)
    }
    pub fn constructor_5_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        field!(this, __vbase_ptr_1).write(VirtualBase::init(
            field_ptr!(this, __vbase_1),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref()),
            );
        }
        if __complete {
            (field_ptr!(
                (this.clone().with(|__s| __s.__vbase_ptr_1.clone())),
                __vbase_ptr
            ))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
            A::constructor_3_base(
                this.clone().with(|__s| __s.__vbase_ptr_1.clone()),
                false,
                RvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr_1.clone() }),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr_1))
            .write(this.clone().with(|__s| __s.__vbase_ptr_1.clone()));
        B::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        C::constructor_3(field_ptr!(this, m), RvalueRef::bind(field_ptr!(_a0, m)));
        field!(this, d).write({ (*_a0.upgrade().deref()).d });
        field!(this, end).write({ (*_a0.upgrade().deref()).end });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Io {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Io_VTable>,
    #[offset(8)]
    pub state: i32,
}
pub struct Io_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Io>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Io>),
    pub __destroy: fn(Ptr<Io>),
}
impl Io {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<Io>(c"2Io"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(__p.clone()));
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
    };
}
impl Polymorphic for Io {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Io>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Io {
    fn delete_virtual(__p: Ptr<Io>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Io {
    fn destroy_virtual(this: LvalueRef<Io>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Io {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Io>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Io::__VTABLE_0));
        field!(this, state).write(_a0.with(|__s| __s.state));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Io::__VTABLE_0));
        field!(this, state).write(0);
    }
}
impl Destructible for Io {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Io::__VTABLE_0));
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
pub struct In {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Io>,
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Io>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<In_VTable>,
}
pub struct In_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<In>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub read: fn(LvalueRef<In>) -> i32,
}
impl In {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<In>(c"2In"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Io>::owner::<In>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Io>::owner::<In>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Io>::owner::<In>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: In_VTable = In_VTable {
        __type: TypeInfo::of::<In>(c"2In"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        read: |__this| In::read(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn read_virtual(this: LvalueRef<In>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().read;
        __f(this)
    }
}
impl Upcast<Io> for In {
    fn upcast(__p: Ptr<In>) -> Ptr<Io> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for In {
    fn dynamic_cast<__D: 'static>(__p: Ptr<In>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl In {
    fn delete_virtual(__p: Ptr<In>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl In {
    fn destroy_virtual(this: LvalueRef<In>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl In {
    pub fn read(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this.with(|__s| __s.__vbase_ptr.clone()), state)
            .with_mut(|__v| __v.prefix_inc().clone());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<In>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<In>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&In::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&In::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<In>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<In>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&In::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&In::__VTABLE_1));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&In::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&In::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Out {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Io>,
    #[offset(16)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Io>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Out_VTable>,
}
pub struct Out_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Out>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub write: fn(LvalueRef<Out>, i32),
}
impl Out {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<Out>(c"3Out"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Io>::owner::<Out>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Io>::owner::<Out>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Io>::owner::<Out>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: Out_VTable = Out_VTable {
        __type: TypeInfo::of::<Out>(c"3Out"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        write: |__this, __a0| Out::write(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn write_virtual(this: LvalueRef<Out>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().write;
        __f(this, __a0)
    }
}
impl Upcast<Io> for Out {
    fn upcast(__p: Ptr<Out>) -> Ptr<Io> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for Out {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Out>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Out {
    fn delete_virtual(__p: Ptr<Out>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Out {
    fn destroy_virtual(this: LvalueRef<Out>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Out {
    pub fn write(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            field!(this.with(|__s| __s.__vbase_ptr.clone()), state).with_mut(|__v| *__v = *__v + x)
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Out>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Out>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Out::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Out::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Out>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Out>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Out::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Out::__VTABLE_1));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&Out::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&Out::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct InOut {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Io>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Io>,
    #[offset(24)]
    #[byte_size(32)]
    pub __base: In,
    #[offset(56)]
    #[byte_size(32)]
    pub __base_1: Out,
}
impl InOut {
    const __VTABLE_0: Io_VTable = Io_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Io>::owner::<InOut>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Io>::owner::<InOut>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Io>::owner::<InOut>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: In_VTable = In_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<InOut>(offset_of_field!(InOut, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        read: |__this| In::read(LvalueRef::bind(__this.as_pointer())),
    };
    const __VTABLE_2: Out_VTable = Out_VTable {
        __type: TypeInfo::of::<InOut>(c"5InOut"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<InOut>(offset_of_field!(InOut, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<InOut>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Io>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<In>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Out>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        write: |__this, __a0| {
            InOut::write(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<InOut>(offset_of_field!(InOut, __base_1)),
                ),
                __a0,
            )
        },
    };
    pub fn write_virtual(this: LvalueRef<InOut>, __a0: i32) {
        Out::write_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1))),
            __a0,
        )
    }
}
impl Upcast<Io> for InOut {
    fn upcast(__p: Ptr<InOut>) -> Ptr<Io> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<In> for InOut {
    fn upcast(__p: Ptr<InOut>) -> Ptr<In> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<InOut> for In {
    fn downcast(__p: Ptr<In>) -> Ptr<InOut> {
        (__p).map_non_null(|__p| __p.derived_ptr::<InOut>(offset_of_field!(InOut, __base)))
    }
}
impl Upcast<Out> for InOut {
    fn upcast(__p: Ptr<InOut>) -> Ptr<Out> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<InOut> for Out {
    fn downcast(__p: Ptr<Out>) -> Ptr<InOut> {
        (__p).map_non_null(|__p| __p.derived_ptr::<InOut>(offset_of_field!(InOut, __base_1)))
    }
}
impl Polymorphic for InOut {
    fn dynamic_cast<__D: 'static>(__p: Ptr<InOut>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl InOut {
    fn delete_virtual(__p: Ptr<InOut>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl InOut {
    fn destroy_virtual(this: LvalueRef<InOut>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl InOut {
    pub fn write(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            field!(this.with(|__s| __s.__vbase_ptr.clone()), state)
                .with_mut(|__v| *__v = *__v + (2 * x))
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<InOut>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<InOut>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        In::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Out::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&InOut::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&InOut::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&InOut::__VTABLE_2));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<InOut>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<InOut>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        In::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Out::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&InOut::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&InOut::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&InOut::__VTABLE_2));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Io::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        In::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Out::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&InOut::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&InOut::__VTABLE_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&InOut::__VTABLE_2));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct I1 {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<I1_VTable>,
}
pub struct I1_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<I1>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<I1>) -> i32,
}
impl I1 {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<I1>(c"2I1"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        f: |__this| pure_virtual_call(),
    };
    pub fn f_virtual(this: LvalueRef<I1>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for I1 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<I1>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl I1 {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<I1>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<I1>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&I1::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct I2 {
    #[offset(8)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<I1>,
    #[offset(16)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<I1>,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<I2_VTable>,
}
pub struct I2_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<I2>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub g: fn(LvalueRef<I2>) -> i32,
}
impl I2 {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<I2>(c"2I2"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<I1>::owner::<I2>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        f: |__this| pure_virtual_call(),
    };
    const __VTABLE_1: I2_VTable = I2_VTable {
        __type: TypeInfo::of::<I2>(c"2I2"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        g: |__this| pure_virtual_call(),
    };
    pub fn g_virtual(this: LvalueRef<I2>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().g;
        __f(this)
    }
}
impl Upcast<I1> for I2 {
    fn upcast(__p: Ptr<I2>) -> Ptr<I1> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for I2 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<I2>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl I2 {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&I2::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<I2>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<I2>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&I2::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<I2>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<I2>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&I2::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&I2::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Impl {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<I1>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<I1>,
}
impl Impl {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<Impl>(c"4Impl"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<I1>::owner::<Impl>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        f: |__this| {
            Impl::f(LvalueRef::bind(VirtualBase::<I1>::owner::<Impl>(
                &(__this.as_pointer()),
            )))
        },
    };
    pub fn f_virtual(this: LvalueRef<Impl>) -> i32 {
        I1::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<I1> for Impl {
    fn upcast(__p: Ptr<Impl>) -> Ptr<I1> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for Impl {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Impl>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Impl {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 42;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Impl::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Impl>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Impl>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Impl::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Impl>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Impl>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                RvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Impl::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Both {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<I1>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<I1>,
    #[offset(16)]
    #[byte_size(24)]
    pub __base: I2,
    #[offset(40)]
    #[byte_size(16)]
    pub __base_1: Impl,
}
impl Both {
    const __VTABLE_0: I1_VTable = I1_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<I1>::owner::<Both>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        f: |__this| {
            Impl::f(LvalueRef::bind(
                (VirtualBase::<I1>::owner::<Both>(&(__this.as_pointer())))
                    .map_non_null(|__p| field_ptr!(__p, __base_1)),
            ))
        },
    };
    const __VTABLE_1: I2_VTable = I2_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<I1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<I2>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Impl>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        g: |__this| {
            Both::g(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base)),
            ))
        },
    };
    pub fn g_virtual(this: LvalueRef<Both>) -> i32 {
        I2::g_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<I1> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<I1> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<I2> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<I2> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Both> for I2 {
    fn downcast(__p: Ptr<I2>) -> Ptr<Both> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Both>(offset_of_field!(Both, __base)))
    }
}
impl Upcast<Impl> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<Impl> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<Both> for Impl {
    fn downcast(__p: Ptr<Impl>) -> Ptr<Both> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Both>(offset_of_field!(Both, __base_1)))
    }
}
impl Polymorphic for Both {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Both>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Both {
    pub fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ Impl::f_virtual(LvalueRef::bind(field_ptr!(this, __base_1))) }) + 1);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        I2::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Impl::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Both>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Both>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        I2::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Impl::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Both>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Both>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            I1::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                RvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        I2::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Impl::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, D::constructor_1());
    field!({ (*d.borrow()).__vbase_ptr.clone() }, z).write(5);
    field!({ (*d.borrow()).m.__vbase_ptr.clone() }, z).write(6);
    printf!(
        b"%d %d %d %d %d %d %d\n",
        { (*{ (*d.borrow()).__vbase_ptr.clone() }.upgrade().deref()).z },
        { (*{ (*d.borrow()).__vbase_ptr_1.clone() }.upgrade().deref()).a },
        { (*d.borrow()).__base.b },
        { (*{ (*d.borrow()).m.__vbase_ptr.clone() }.upgrade().deref()).z },
        { (*d.borrow()).m.c },
        { (*d.borrow()).d },
        { (*d.borrow()).end }
    );
    object!(e, D::constructor_2(8));
    printf!(
        b"%d %d\n",
        { (*{ (*e.borrow()).__vbase_ptr.clone() }.upgrade().deref()).z },
        {
            (*({ B::self_(LvalueRef::bind(field_ptr!(e.as_pointer(), __base))) })
                .as_pointer()
                .with(|__s| __s.__vbase_ptr.clone())
                .upgrade()
                .deref())
            .z
        }
    );
    object!(f, D::constructor_4(LvalueRef::bind(e.as_pointer())));
    field!({ (*f.borrow()).__vbase_ptr.clone() }, z).with_mut(|__v| __v.postfix_inc());
    printf!(
        b"%d %d %d\n",
        { (*{ (*e.borrow()).__vbase_ptr.clone() }.upgrade().deref()).z },
        { (*{ (*f.borrow()).__vbase_ptr.clone() }.upgrade().deref()).z },
        { (*{ (*f.borrow()).m.__vbase_ptr.clone() }.upgrade().deref()).z }
    );
    let mut z: Ptr<Z> = ({ (*e.borrow()).__vbase_ptr.clone() });
    let mut a: Ptr<A> = ({ (*e.borrow()).__vbase_ptr_1.clone() });
    printf!(
        b"%d %d\n",
        z.with(|__s| __s.z),
        (({ (a).clone() } == {
            (({ B::self_(LvalueRef::bind(field_ptr!(e.as_pointer(), __base))) }).as_pointer())
        }) as i32)
    );
    let mut n: Ptr<D> = Ptr::<D>::null();
    let mut nz: Ptr<Z> = (n).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
    printf!(b"%d\n", (((nz).is_null()) as i32));
    object!(io, InOut::constructor_1());
    let i: Ptr<In> = field_ptr!(io.as_pointer(), __base);
    let o: Ptr<Out> = field_ptr!(io.as_pointer(), __base_1);
    ({ Out::write_virtual(LvalueRef::bind((o).clone()), 5) });
    printf!(
        b"%d\n",
        ({ In::read_virtual(LvalueRef::bind((i).clone()),) })
    );
    let mut p: Ptr<Io> = ({ (*io.borrow()).__vbase_ptr.clone() });
    printf!(
        b"%d %d\n",
        p.with(|__s| __s.state),
        (({
            {
                let __p = (p).clone();
                if __p.is_null() {
                    Ptr::<Out>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(__p.clone(), ::std::any::TypeId::of::<Out>())
                        .map_or(Ptr::<Out>::null(), |__r| *__r.downcast().unwrap())
                }
            }
        } == { (o).clone() }) as i32)
    );
    object!(b, Both::constructor_1());
    let mut i1: Ptr<I1> = ({ (*b.borrow()).__vbase_ptr.clone() });
    let mut i2: Ptr<I2> = (field_ptr!(b.as_pointer(), __base));
    printf!(
        b"%d %d %d\n",
        ({ I1::f_virtual(LvalueRef::bind((i1).clone()),) }),
        ({ I1::f_virtual(LvalueRef::bind(i2.with(|__s| __s.__vbase_ptr.clone())),) }),
        ({ I2::g_virtual(LvalueRef::bind((i2).clone()),) })
    );
    object!(mut v, (CxxVector<D>), |v| CxxVector::construct((v), ()));
    {
        let mut k: i32 = 0;
        'loop_: while (k < 5) {
            'for_body: {
                {
                    temporary!(__tmp_0: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (&mut v),
                        (temporary!(__tmp_0, D::constructor_2(__tmp_0.as_pointer(), k)))
                            .bind_rvalue(),
                    )
                };
            }
            k.postfix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<D>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<D>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<D> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(
                b"%d%d ",
                { (*x.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).z },
                x.with(|__s| __s.end)
            );
        }
    }
    printf!(b"\n");
    object!(mut q, (CxxVector<std_shared_ptr_Io_>), |q| {
        CxxVector::construct((q), ())
    });
    {
        temporary!(__tmp_2: Value<std_shared_ptr_InOut_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std_shared_ptr_Io_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut q),
            (temporary!(
                __tmp_1,
                std_shared_ptr_Io_::constructor_12_1(
                    __tmp_1.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_2,
                        ({ make_shared_0(__tmp_2.as_pointer(),) })
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: Value<std_shared_ptr_In_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std_shared_ptr_Io_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut q),
            (temporary!(
                __tmp_3,
                std_shared_ptr_Io_::constructor_12_2(
                    __tmp_3.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_4,
                        ({ make_shared_1(__tmp_4.as_pointer(),) })
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let __begin1: Value<RandomAccessIterator<std_shared_ptr_Io_>> =
            Rc::new(RefCell::new((q).begin()));
        let __end1: Value<RandomAccessIterator<std_shared_ptr_Io_>> =
            Rc::new(RefCell::new((q).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_shared_ptr_Io_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(
                b"%d ",
                ((!(({
                    let __p = ({ std_shared_ptr_Io_::get(LvalueRef::bind((x).clone())) });
                    if __p.is_null() {
                        Ptr::<Out>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(__p.clone(), ::std::any::TypeId::of::<Out>())
                            .map_or(Ptr::<Out>::null(), |__r| *__r.downcast().unwrap())
                    }
                })
                .is_null())) as i32)
            );
        }
    }
    printf!(b"\n");
    0
}
impl Constructor<(RvalueRef<Self>,)> for D {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        D::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_Io_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_Io_::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_InOut_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_InOut_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_InOut_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_InOut_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_In_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_In_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_In_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_In_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Io_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Io_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Io_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Io_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
