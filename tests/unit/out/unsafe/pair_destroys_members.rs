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
impl std_shared_ptr_T_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut T) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_T_::__new_block_39_struct_T(p, FalseType));
        std_shared_ptr_T_::__share_this_43_struct_T(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_T_ {
    pointer_: *mut T,
    block_: *mut std___control_block,
}
impl std_shared_ptr_T_ {
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_T_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_T_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    unsafe fn __new_block_39_struct_T(
        mut p: *mut T,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<T>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_T_ =
                        Box::leak(Box::new(<std___pointer_block_T_>::zero_init()));
                    std___pointer_block_T_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_T_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut T,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_T_;
    }
    unsafe fn __share_this_43_struct_T(this: LvalueRef<Self>, mut p: *mut T) {
        let this = this.as_ptr() as *mut std_shared_ptr_T_;
        std_shared_ptr_T_::__share_42_struct_T_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_T_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_T_;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_T_ {
    pub __base: std___control_block,
    pointer_: *mut T,
}
impl std___pointer_block_T_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_T_>(c"St15__pointer_blockI1TE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_T_, __base) as *mut std___pointer_block_T_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_T_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_T_, __base) as *mut std___pointer_block_T_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std___pointer_block_T_, __base) as *mut std___pointer_block_T_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_T_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_T_,
                __base
            )
                as *mut std___pointer_block_T_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_T_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_T_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_T_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_T_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_T_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_T_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_T_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut T) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_T_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_T_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_T_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_T_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_T_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_T_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_T_ {}
pub unsafe fn make_shared_0(__return: *mut std_shared_ptr_T_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut T = {
        let __p: *mut T = Box::leak(Box::new(<T>::zero_init()));
        T::constructor_1(__p, *args);
        __p
    };
    std_shared_ptr_T_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"T%d ".as_ptr() as *const libc::c_char, v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut T;
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(p, (i32, T), |p| {
            temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = 1);
                temporary!(__tmp_1 = 2);
                pair_construct_1(
                    p,
                    RvalueRef::bind(&mut __tmp_0),
                    RvalueRef::bind(&mut __tmp_1),
                )
            }
        });
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        object!(q, (T, T), |q| {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_2 = 4);
                pair_construct_2(
                    q,
                    LvalueRef::bind(&mut (p).1),
                    RvalueRef::bind(&mut __tmp_2),
                )
            }
        });
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
        object!(r, (i32, T), |r| {
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_4: T = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_3 = 1);
                temporary!(__tmp_4, T::constructor_1(&raw mut __tmp_4, 5));
                make_pair_3(
                    r,
                    RvalueRef::bind(&mut __tmp_3),
                    RvalueRef::bind(&mut __tmp_4),
                )
            }
        });
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(p, (i32, std_shared_ptr_T_), |p| {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_shared_ptr_T_ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = 1);
                temporary!(__tmp_6, {
                    temporary!(__tmp_7 = 3);
                    make_shared_0(&raw mut __tmp_6, RvalueRef::bind(&mut __tmp_7))
                });
                pair_construct_4(
                    p,
                    RvalueRef::bind(&mut __tmp_5),
                    RvalueRef::bind(&mut __tmp_6),
                )
            }
        });
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(v, CxxVector<(i32, T)>, |v| Constructor::construct(v, ()));
        CxxVector::reserve((&mut v).bind_lvalue(), 3_usize);
        &mut *CxxVector::emplace_back(
            (&mut v).bind_lvalue(),
            (
                <RvalueRef<i32>>::bind(&mut (1)),
                <RvalueRef<i32>>::bind(&mut (9)),
            ),
        );
        {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_8: (i32, T) = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut v).bind_lvalue(),
                (temporary!(__tmp_8, {
                    temporary!(__tmp_9 = 2);
                    temporary!(__tmp_10 = 8);
                    pair_construct_1(
                        &raw mut __tmp_8,
                        RvalueRef::bind(&mut __tmp_9),
                        RvalueRef::bind(&mut __tmp_10),
                    )
                }))
                .bind_rvalue(),
            )
        };
        libc::printf(c"| ".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn make_pair_3(__return: *mut (i32, T), x: RvalueRef<i32>, y: RvalueRef<T>) {
    let x = x.as_ptr() as *mut i32;
    let y = y.as_ptr() as *mut T;
    {
        pair_construct_5(__return, RvalueRef::bind(x), RvalueRef::bind(y));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<(i32, T)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, T) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, T)>;
    return <CxxAllocator<(i32, T)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<(i32, T)>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, T)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, T)>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<(i32, T)>>,
    mut object: *mut (i32, T),
    args: RvalueRef<(i32, T)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, T)>;
    let args = args.as_ptr() as *mut (i32, T);
    {
        let __p: *mut (i32, T) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<(i32, T)>>,
    mut object: *mut (i32, T),
    args: LvalueRef<Const<(i32, T)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, T)>;
    let args = args.as_ptr() as *const (i32, T);
    {
        let __p: *mut (i32, T) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_destroy_10(
    _a0: LvalueRef<CxxAllocator<(i32, T)>>,
    mut object: *mut (i32, T),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, T)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn pair_construct_1(
    __return: *mut (i32, T),
    first: RvalueRef<i32>,
    second: RvalueRef<i32>,
) {
    let first = first.as_ptr() as *mut i32;
    let second = second.as_ptr() as *mut i32;
    {
        (&raw mut (*__return).0).write(*first);
        T::constructor_1(&raw mut (*__return).1, *second);
    };
    return;
}
pub unsafe fn pair_construct_2(__return: *mut (T, T), first: LvalueRef<T>, second: RvalueRef<i32>) {
    let first = first.as_ptr() as *mut T;
    let second = second.as_ptr() as *mut i32;
    {
        T::constructor_2(&raw mut (*__return).0, LvalueRef::bind(first));
        T::constructor_1(&raw mut (*__return).1, *second);
    };
    return;
}
pub unsafe fn pair_construct_4(
    __return: *mut (i32, std_shared_ptr_T_),
    first: RvalueRef<i32>,
    second: RvalueRef<std_shared_ptr_T_>,
) {
    let first = first.as_ptr() as *mut i32;
    let second = second.as_ptr() as *mut std_shared_ptr_T_;
    {
        (&raw mut (*__return).0).write(*first);
        std_shared_ptr_T_::constructor_11(&raw mut (*__return).1, RvalueRef::bind(second));
    };
    return;
}
pub unsafe fn pair_construct_5(
    __return: *mut (i32, T),
    first: RvalueRef<i32>,
    second: RvalueRef<T>,
) {
    let first = first.as_ptr() as *mut i32;
    let second = second.as_ptr() as *mut T;
    {
        (&raw mut (*__return).0).write(*first);
        T::constructor_2(&raw mut (*__return).1, LvalueRef::bind(second));
    };
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, T)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, T)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, T)>>,
        p: *mut (i32, T),
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(i32, T)>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut (i32, T) = (p as *mut ::libc::c_void).cast();
            pair_construct_1(__p, RvalueRef::bind(args_2), RvalueRef::bind(args_3));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        T::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for T {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        T::constructor_2(__return, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_T_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_shared_ptr_T_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_T_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_T_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
