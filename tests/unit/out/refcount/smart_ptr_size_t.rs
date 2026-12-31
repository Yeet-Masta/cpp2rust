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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_unsigned_long_ {}
impl std_default_delete_unsigned_long_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<u64>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<u64>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<u64>,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<u64>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_unsigned_long_> =
            Rc::new(RefCell::new(<std_default_delete_unsigned_long_>::default()));
        std_default_delete_unsigned_long_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let mut old: Ptr<u64> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            });
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: Ptr::<u64>::null(),
            }
        }
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<u64>) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<u64> {
        let this = this.as_pointer();
        let mut p: Ptr<u64> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , )
        });
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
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
impl std_shared_ptr_unsigned_long_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<u64>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                std_shared_ptr_unsigned_long_::__new_block_39_unsigned_long((p).clone(), FalseType)
            }),
        );
        ({
            std_shared_ptr_unsigned_long_::__share_this_43_unsigned_long(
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
pub struct std_shared_ptr_unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<u64>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_unsigned_long_ {
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_unsigned_long_>) {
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
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    pub fn reset_25_unsigned_long_void(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_unsigned_long_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0,
                        std_shared_ptr_unsigned_long_::constructor_3_1(
                            __tmp_0.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
    }
    fn __new_block_39_unsigned_long(mut p: Ptr<u64>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<u64>() > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_unsigned_long_ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_unsigned_long_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_42_unsigned_long_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<u64>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_unsigned_long(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_unsigned_long_::__share_42_unsigned_long_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_unsigned_long_ {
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
pub struct std___pointer_block_unsigned_long_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<u64>,
}
impl std___pointer_block_unsigned_long_ {
    const __VTABLE_0: std___control_block_VTable =
        std___control_block_VTable {
            __type: TypeInfo::of::<std___pointer_block_unsigned_long_>(c"St15__pointer_blockImE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___pointer_block_unsigned_long_>(
                    offset_of_field!(std___pointer_block_unsigned_long_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___pointer_block_unsigned_long_>() {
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
                let __p = (__this).derived_ptr::<std___pointer_block_unsigned_long_>(
                    offset_of_field!(std___pointer_block_unsigned_long_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___pointer_block_unsigned_long_>(
                    offset_of_field!(std___pointer_block_unsigned_long_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            dispose: |__this| {
                std___pointer_block_unsigned_long_::dispose(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___pointer_block_unsigned_long_>(
                        offset_of_field!(std___pointer_block_unsigned_long_, __base),
                    ),
                ))
            },
            deleter: |__this, __a0| {
                std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
            },
        };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_unsigned_long_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_unsigned_long_ {
    fn upcast(__p: Ptr<std___pointer_block_unsigned_long_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_unsigned_long_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_unsigned_long_>(offset_of_field!(
                std___pointer_block_unsigned_long_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_unsigned_long_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_unsigned_long_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_unsigned_long_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_unsigned_long_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_unsigned_long_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_unsigned_long_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<u64>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.pointer_.clone()).delete();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_unsigned_long_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_unsigned_long_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_unsigned_long_ {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_1_1()
    );
    ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
            LvalueRef::bind(u.as_pointer()),
            Ptr::alloc((3_usize as u64)),
        )
    });
    printf!(
        b"%zu ",
        (({
            std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                LvalueRef::bind(u.as_pointer()),
            )
        })
        .as_pointer()
        .read())
    );
    let mut p: Ptr<usize> = Ptr::alloc(4_usize);
    ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
            LvalueRef::bind(u.as_pointer()),
            (p).reinterpret_cast::<u64>(),
        )
    });
    printf!(
        b"%zu ",
        (({
            std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                LvalueRef::bind(u.as_pointer()),
            )
        })
        .as_pointer()
        .read())
    );
    object!(
        v,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_3_2(
            Ptr::alloc((5_usize as u64))
        )
    );
    printf!(
        b"%zu ",
        (({
            std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                LvalueRef::bind(v.as_pointer()),
            )
        })
        .as_pointer()
        .read())
    );
    object!(
        s,
        std_shared_ptr_unsigned_long_::constructor_3_1(Ptr::alloc((6_usize as u64)))
    );
    ({
        std_shared_ptr_unsigned_long_::reset_25_unsigned_long_void(
            LvalueRef::bind(s.as_pointer()),
            Ptr::alloc((7_usize as u64)),
        )
    });
    printf!(
        b"%zu %ld\n",
        (({ std_shared_ptr_unsigned_long_::operator_deref(LvalueRef::bind(s.as_pointer()),) })
            .as_pointer()
            .read()),
        ({ std_shared_ptr_unsigned_long_::use_count(LvalueRef::bind(s.as_pointer()),) })
    );
    let mut r: Ptr<usize> = ({
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::release(LvalueRef::bind(
            v.as_pointer(),
        ))
    })
    .reinterpret_cast::<usize>();
    printf!(b"%zu\n", (r.read()));
    r.delete();
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_unsigned_long_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_unsigned_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_unsigned_long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_unsigned_long_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
