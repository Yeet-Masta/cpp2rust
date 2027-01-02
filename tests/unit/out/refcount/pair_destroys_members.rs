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
    pub fn operator_ne(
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
        }) != 0;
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
impl std_shared_ptr_T_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<T>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_T_::__new_block_39_struct_T((p).clone(), FalseType) });
        {
            std_shared_ptr_T_::__share_this_43_struct_T(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_T_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<T>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_T_ {
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_T_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<T>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    fn __new_block_39_struct_T(mut p: Ptr<T>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(4usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_T_ as ZeroInitialization>::zero_init());
                    std___pointer_block_T_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_42_struct_T_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<T>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_T(this: LvalueRef<Self>, mut p: Ptr<T>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_T_::__share_42_struct_T_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_T_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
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
pub struct std___pointer_block_T_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<T>,
}
impl std___pointer_block_T_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_T_>(c"St15__pointer_blockI1TE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_T_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                std___pointer_block_T_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_T_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_T_>(offset_of_field!(
                    std___pointer_block_T_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_T_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_T_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_T_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_T_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<T>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_T_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_T_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_T_ {}
pub fn make_shared_0(__return: Ptr<std_shared_ptr_T_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<T> = {
        let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
        T::constructor_1(__p.clone(), args.read());
        __p
    };
    std_shared_ptr_T_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"T%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        printf!(b"c%d ", field!(this, v).read());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d ", field!(this, v).read());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(p, (Value<i32>, Value<T>), |p| {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
                pair_construct_1(
                    p.clone(),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        });
        printf!(b"| ");
        object!(q, (Value<T>, Value<T>), |q| {
            temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                pair_construct_2(
                    q.clone(),
                    LvalueRef::bind({ (*p.borrow()).1.as_pointer() }),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            }
        });
        printf!(b"| ");
        object!(r, (Value<i32>, Value<T>), |r| {
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_3 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_4, T::constructor_1(__tmp_4.as_pointer(), 5));
                make_pair_3(
                    r.clone(),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        });
        printf!(b"| ");
    }
    printf!(b"\n");
    {
        object!(p, (Value<i32>, Value<std_shared_ptr_T_>), |p| {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<std_shared_ptr_T_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_6, {
                    temporary!(__tmp_7 = Rc::new(RefCell::new(3)));
                    make_shared_0(__tmp_6.as_pointer(), RvalueRef::bind(__tmp_7.as_pointer()))
                });
                pair_construct_4(
                    p.clone(),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            }
        });
    }
    printf!(b"\n");
    {
        object!(mut v, CxxVector<(Value<i32>, Value<T>)>, |v| {
            CxxVector::construct(v, ())
        });
        CxxVector::reserve(&mut v, 3_usize);
        CxxVector::emplace_back(
            &mut v,
            (
                <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
                <RvalueRef<i32>>::bind((Rc::new(RefCell::new(9))).as_pointer()),
            ),
        );
        {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<(Value<i32>, Value<T>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                &mut v,
                (temporary!(__tmp_8, {
                    temporary!(__tmp_9 = Rc::new(RefCell::new(2)));
                    temporary!(__tmp_10 = Rc::new(RefCell::new(8)));
                    pair_construct_1(
                        __tmp_8.as_pointer(),
                        RvalueRef::bind(__tmp_9.as_pointer()),
                        RvalueRef::bind(__tmp_10.as_pointer()),
                    )
                }))
                .bind_rvalue(),
            )
        };
        printf!(b"| ");
    }
    printf!(b"\n");
    0
}
pub fn make_pair_3(__return: Ptr<(Value<i32>, Value<T>)>, x: RvalueRef<i32>, y: RvalueRef<T>) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    {
        {
            pair_construct_5(
                __return.clone(),
                RvalueRef::bind((x).clone()),
                RvalueRef::bind((y).clone()),
            )
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<i32>, Value<T>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<i32>, Value<T>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<T>)>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    mut object: Ptr<(Value<i32>, Value<T>)>,
    args: RvalueRef<(Value<i32>, Value<T>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<T>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    mut object: Ptr<(Value<i32>, Value<T>)>,
    args: LvalueRef<Const<(Value<i32>, Value<T>)>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<T>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_destroy_10(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
    mut object: Ptr<(Value<i32>, Value<T>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn pair_construct_1(
    __return: Ptr<(Value<i32>, Value<T>)>,
    first: RvalueRef<i32>,
    second: RvalueRef<i32>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(first.read());
        T::constructor_1(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            second.read(),
        );
    };
    return;
}
pub fn pair_construct_2(
    __return: Ptr<(Value<T>, Value<T>)>,
    first: LvalueRef<T>,
    second: RvalueRef<i32>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        T::constructor_2(
            (__return.clone()).with(|__p| __p.0.as_pointer()),
            LvalueRef::bind((first).clone()),
        );
        T::constructor_1(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            second.read(),
        );
    };
    return;
}
pub fn pair_construct_4(
    __return: Ptr<(Value<i32>, Value<std_shared_ptr_T_>)>,
    first: RvalueRef<i32>,
    second: RvalueRef<std_shared_ptr_T_>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(first.read());
        std_shared_ptr_T_::constructor_11(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub fn pair_construct_5(
    __return: Ptr<(Value<i32>, Value<T>)>,
    first: RvalueRef<i32>,
    second: RvalueRef<T>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(first.read());
        T::constructor_2(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            LvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<T>)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<T>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<T>)>>,
        p: Ptr<(Value<i32>, Value<T>)>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<T>)>();
            {
                pair_construct_1(
                    __p.clone(),
                    RvalueRef::bind((args_2).clone()),
                    RvalueRef::bind((args_3).clone()),
                )
            };
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        T::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        T::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_T_ {}
libcc2rs::foreign_struct!(std_is_array_T_);
impl CopyAssignable for std_shared_ptr_T_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_T_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
