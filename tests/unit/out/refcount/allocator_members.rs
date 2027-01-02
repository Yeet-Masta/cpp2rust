extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<i32>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_int_::__share_this_43_int(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
    fn __share_42_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_int_::__share_42_int_struct_std_integral_constant__Bool__false_(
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
pub fn __destroy_shared_1(allocator: LvalueRef<MyAlloc_int_>, mut p: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        {
            {
                allocator_traits_destroy_2(LvalueRef::bind((allocator).clone()), (p).clone())
            };
        }
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: TrueType,
        allocator: LvalueRef<Const<MyAlloc_int_>>,
    ) {
        let allocator = allocator.const_cast();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write((*allocator.upgrade().deref()).clone());
        field!(this, pointer_).write({
            allocator_traits_allocate_3(LvalueRef::bind(field_ptr!(this, allocator_)), 1_usize)
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(1_usize);
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                allocator_traits_construct_4(LvalueRef::bind(field_ptr!(this, allocator_)), {
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(
                        LvalueRef::bind(this.clone()),
                    )
                })
            };
            field!(this, size_).write(1_usize);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_::clear(
                        LvalueRef::bind(this.clone()),
                    )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: MyAlloc_int_,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(
            c"St17__allocated_blockIi7MyAllocIiESt18__value_initializeE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(
                    offset_of_field!(
                        std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(
                    offset_of_field!(
                        std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(
                    offset_of_field!(
                        std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(offset_of_field!(std___allocated_block_int__MyAlloc_int___std___value_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    fn delete_virtual(__p: Ptr<std___allocated_block_int__MyAlloc_int___std___value_initialize_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::__address(
                field!(this, pointer_).cloned(),
            )
        };
    }
    fn __address(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_1(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    ({
                        std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .offset((field!(this, size_).read()) as isize),
                )
            };
        }
        ({
            allocator_traits_deallocate_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                field!(this, capacity_).read(),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___allocated_block_int__MyAlloc_int___std___value_initialize_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write(field!(_a0, allocator_).cloned());
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write({ (*_a0.upgrade().deref()).allocator_.clone() });
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
}
pub fn allocate_shared_6(
    __return: Ptr<std_shared_ptr_int_>,
    allocator: LvalueRef<Const<MyAlloc_int_>>,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<std___allocated_block_int__MyAlloc_int___std___value_initialize_> = {
        temporary!(__tmp_0: Value<MyAlloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_int__MyAlloc_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::constructor_2_1(
                __p.clone(),
                TrueType,
                LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new((*allocator.upgrade().deref()).clone()))
                )),
            );
            __p
        }
    };
    std_shared_ptr_int_::constructor_16(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(LvalueRef::bind(
                (block).clone(),
            ))
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct MyAlloc_int__rebind_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct MyAlloc_int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CxxAllocator<i32>,
}
impl MyAlloc_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(CxxAllocator::zero_init());
    }
    pub fn construct(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            let __p = ((p).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(0_i32);
            __p
        };
    }
    pub fn destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MyAlloc_int_::constructor_1());
    object!(p, std_shared_ptr_int_, |p| ({
        allocate_shared_6(p.clone(), LvalueRef::bind(a.as_pointer()))
    }));
    let mut q: Ptr<i32> = <CxxAllocator<i32> as Cpp17Allocator>::allocate(
        (field_ptr!(a.as_pointer(), __base)).bind_lvalue(),
        3_usize,
    );
    elem!(q, 0).write(4);
    printf!(
        b"%d %d\n",
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(p.as_pointer()),) })
            .as_pointer()
            .read(),
        elem!(q, 0).read()
    );
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        (field_ptr!(a.as_pointer(), __base)).bind_lvalue(),
        (q).clone(),
        3_usize,
    );
    let mut r: Ptr<i32> = {
        allocator_allocate_7(
            LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
            3_usize,
            AnyPtr::default(),
        )
    };
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        (field_ptr!(a.as_pointer(), __base)).bind_lvalue(),
        (r).clone(),
        3_usize,
    );
    let s: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_s = DestroyGuard::new(&s);
    let mut t: Ptr<i32> =
        { allocator_allocate_7(LvalueRef::bind(s.as_pointer()), 3_usize, (r).to_any()) };
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        (s.as_pointer()).bind_lvalue(),
        (t).clone(),
        3_usize,
    );
    t = { allocator_traits_allocate_8(LvalueRef::bind(s.as_pointer()), 3_usize, (r).to_any()) };
    printf!(
        b"%d\n",
        ((!((t).is_null()))
            && (<CxxAllocator<i32> as AllocatorTraits>::max_size(
                (s.as_pointer()).bind_lvalue_const()
            ) > 1000_usize)
            && ((({ allocator_max_size_9(LvalueRef::bind(s.as_pointer()),) }) as usize)
                > 1000_usize)) as i32
    );
    {
        allocator_traits_deallocate_10(LvalueRef::bind(s.as_pointer()), (t).clone(), 3_usize)
    };
    0
}
pub fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_traits_allocate_3(
    allocator: LvalueRef<MyAlloc_int_>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
        (field_ptr!(allocator, __base)).bind_lvalue(),
        size,
    );
}
pub fn __allocator_allocate_11(
    mut _a0: i32,
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
    mut hint: AnyPtr,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { allocator_allocate_7(LvalueRef::bind((allocator).clone()), size, hint) };
}
pub fn allocator_traits_allocate_8(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
    mut hint: AnyPtr,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { __allocator_allocate_11(0, LvalueRef::bind((allocator).clone()), size, hint) };
}
pub fn allocator_traits_deallocate_5(
    allocator: LvalueRef<MyAlloc_int_>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        (field_ptr!(allocator, __base)).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
pub fn allocator_traits_deallocate_10(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
pub fn __allocator_construct_12(
    mut _a0: i32,
    allocator: LvalueRef<MyAlloc_int_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        MyAlloc_int_::construct(LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
pub fn allocator_traits_construct_4(allocator: LvalueRef<MyAlloc_int_>, mut object: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_12(0, LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
pub fn __allocator_destroy_13(
    mut _a0: i32,
    allocator: LvalueRef<MyAlloc_int_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        MyAlloc_int_::destroy(LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
pub fn allocator_traits_destroy_2(allocator: LvalueRef<MyAlloc_int_>, mut object: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_destroy_13(0, LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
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
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
