#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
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
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut _a0: TrueType,
        mut p: *mut i32,
        mut block: *mut std___control_block,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(block);
        std_shared_ptr_int_::__share_this_43_int(LvalueRef::bind(this), p);
    }
    unsafe fn __share_42_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
    }
    unsafe fn __share_this_43_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::__share_42_int_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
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
pub unsafe fn __destroy_shared_0(allocator: LvalueRef<MyAlloc_int_>, mut p: *mut i32) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    {
        {
            allocator_traits_destroy_1(LvalueRef::bind(allocator), p);
        }
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: TrueType,
        allocator: LvalueRef<Const<MyAlloc_int_>>,
    ) {
        let allocator = allocator.as_ptr() as *const MyAlloc_int_;
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write((*allocator).clone());
        (&raw mut (*this).pointer_).write(allocator_traits_allocate_2(
            LvalueRef::bind(&mut (*this).allocator_),
            1_usize,
        ));
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(1_usize);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            {
                let _allocator: *mut MyAlloc_int_ = &mut (*this).allocator_;
                let _object: *mut i32 =
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(
                        LvalueRef::bind((this).cast_const()),
                    );
                allocator_traits_construct_3(LvalueRef::bind(_allocator), _object)
            };
            (*this).size_ = 1_usize;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___allocated_block_int__MyAlloc_int___std___value_initialize_::clear(
                    LvalueRef::bind(this),
                );
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
static mut units_4: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<i32>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    pub __base: std___control_block,
    allocator_: MyAlloc_int_,
    pointer_: *mut i32,
    size_: usize,
    capacity_: usize,
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___allocated_block_int__MyAlloc_int___std___value_initialize_>(
            c"St17__allocated_blockIi7MyAllocIiESt18__value_initializeE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                __base
            )
                as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::dispose(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_,
                    __base
                )
                    as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_),
            )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    unsafe fn delete_virtual(
        __p: *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_int__MyAlloc_int___std___value_initialize_ {
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        std___allocated_block_int__MyAlloc_int___std___value_initialize_::clear(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr()
            as *const std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        {
            return std___allocated_block_int__MyAlloc_int___std___value_initialize_::__address_5_int ( ( * this ) . pointer_ , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        'loop_: while ((*this).size_) > (0_usize) {
            (*this).size_.prefix_dec();
            {
                let _allocator: *mut MyAlloc_int_ = &mut (*this).allocator_;
                let _p: *mut i32 =
                    std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(
                        LvalueRef::bind((this).cast_const()),
                    )
                    .offset(((*this).size_) as isize);
                __destroy_shared_0(LvalueRef::bind(_allocator), _p)
            };
        }
        ({
            let _allocator: *mut MyAlloc_int_ = &mut (*this).allocator_;
            let _pointer: *mut i32 = (*this).pointer_;
            let _size: usize = ((*this).capacity_).wrapping_mul(1 as usize);
            allocator_traits_deallocate_5(LvalueRef::bind(_allocator), _pointer, _size)
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___allocated_block_int__MyAlloc_int___std___value_initialize_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write((*_a0).allocator_.clone());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___allocated_block_int__MyAlloc_int___std___value_initialize_>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___allocated_block_int__MyAlloc_int___std___value_initialize_::__VTABLE_0,
        ));
        (&raw mut (*this).allocator_).write((*_a0).allocator_.clone());
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        (&raw mut (*this).size_).write((*_a0).size_);
        (&raw mut (*this).capacity_).write((*_a0).capacity_);
    }
    unsafe fn __address_5_int(mut pointer: *mut i32) -> *mut i32 {
        return pointer;
    }
}
pub unsafe fn allocate_shared_6(
    __return: *mut std_shared_ptr_int_,
    allocator: LvalueRef<Const<MyAlloc_int_>>,
) {
    let allocator = allocator.as_ptr() as *const MyAlloc_int_;
    let mut block: *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_ = {
        temporary!(__tmp_0: MyAlloc_int_ = ZeroInitialization::zero_init());
        {
            let __p: *mut std___allocated_block_int__MyAlloc_int___std___value_initialize_ =
                Box::leak(Box::new(
                    <std___allocated_block_int__MyAlloc_int___std___value_initialize_>::zero_init(),
                ));
            std___allocated_block_int__MyAlloc_int___std___value_initialize_::constructor_2_1(
                __p,
                TrueType,
                LvalueRef::bind(temporary!(__tmp_0 = (*allocator).clone())),
            );
            __p
        }
    };
    std_shared_ptr_int_::constructor_16(
        __return,
        TrueType,
        std___allocated_block_int__MyAlloc_int___std___value_initialize_::get(LvalueRef::bind(
            &raw const (*(block).cast_const()),
        )),
        base_ptr!(block, __base) as *mut std___control_block,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct MyAlloc_int__rebind_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct MyAlloc_int_ {
    pub __base: CxxAllocator<i32>,
}
impl MyAlloc_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(CxxAllocator::zero_init());
    }
    pub unsafe fn construct(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut MyAlloc_int_;
        {
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write(0_i32);
            __p
        };
    }
    pub unsafe fn destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut MyAlloc_int_;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MyAlloc_int_::constructor_1());
    object!(p, std_shared_ptr_int_, |p| allocate_shared_6(
        p,
        LvalueRef::bind(&a),
    ));
    let mut q: *mut i32 =
        <CxxAllocator<i32> as Cpp17Allocator>::allocate((&mut a.__base).bind_lvalue(), 3_usize);
    (*q.offset((0) as isize)) = 4;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const p))).as_ptr()
            as *mut i32),
        *q.offset((0) as isize),
    );
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((&mut a.__base).bind_lvalue(), q, 3_usize);
    let mut r: *mut i32 =
        allocator_allocate_7(LvalueRef::bind(&mut a.__base), 3_usize, std::ptr::null());
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((&mut a.__base).bind_lvalue(), r, 3_usize);
    let mut s: CxxAllocator<i32> = CxxAllocator::zero_init();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut t: *mut i32 =
        allocator_allocate_7(LvalueRef::bind(&mut s), 3_usize, r as *const ::libc::c_void);
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((&mut s).bind_lvalue(), t, 3_usize);
    t = allocator_traits_allocate_8(LvalueRef::bind(&mut s), 3_usize, r as *const ::libc::c_void);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((!((t).is_null()))
            && ((<CxxAllocator<i32> as AllocatorTraits>::max_size((&mut s).bind_lvalue_const()))
                > (1000_usize))
            && ((allocator_max_size_9(LvalueRef::bind(&s)) as usize) > (1000_usize)))
            as i32,
    );
    allocator_traits_deallocate_10(LvalueRef::bind(&mut s), t, 3_usize);
    0
}
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_traits_allocate_2(
    allocator: LvalueRef<MyAlloc_int_>,
    mut size: usize,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
        (&mut (*allocator).__base).bind_lvalue(),
        size,
    );
}
pub unsafe fn __allocator_allocate_11(
    mut _a0: i32,
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
    mut hint: *const ::libc::c_void,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    return allocator_allocate_7(LvalueRef::bind(allocator), size, hint);
}
pub unsafe fn allocator_traits_allocate_8(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
    mut hint: *const ::libc::c_void,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    return __allocator_allocate_11(0, LvalueRef::bind(allocator), size, hint);
}
pub unsafe fn allocator_traits_deallocate_5(
    allocator: LvalueRef<MyAlloc_int_>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        (&mut (*allocator).__base).bind_lvalue(),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_10(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate((allocator).bind_lvalue(), pointer, size);
}
pub unsafe fn __allocator_construct_12(
    mut _a0: i32,
    allocator: LvalueRef<MyAlloc_int_>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    MyAlloc_int_::construct(LvalueRef::bind(&raw mut (*allocator)), object);
}
pub unsafe fn allocator_traits_construct_3(
    allocator: LvalueRef<MyAlloc_int_>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    __allocator_construct_12(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn __allocator_destroy_13(
    mut _a0: i32,
    allocator: LvalueRef<MyAlloc_int_>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    MyAlloc_int_::destroy(LvalueRef::bind(&raw mut (*allocator)), object);
}
pub unsafe fn allocator_traits_destroy_1(allocator: LvalueRef<MyAlloc_int_>, mut object: *mut i32) {
    let allocator = allocator.as_ptr() as *mut MyAlloc_int_;
    __allocator_destroy_13(0, LvalueRef::bind(allocator), object);
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const units_4);
}
