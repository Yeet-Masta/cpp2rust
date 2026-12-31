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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_long_ {
    __empty: u8,
}
impl std_default_delete_unsigned_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = (this.as_ptr() as *const std_default_delete_unsigned_long_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub pointer_: *mut u64,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut u64) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut deleter: std_default_delete_unsigned_long_ =
            <std_default_delete_unsigned_long_>::default();
        std_default_delete_unsigned_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ );
        let mut old: *mut u64 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut u64) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = (this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut u64 {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        let mut p: *mut u64 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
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
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_shared_ptr_unsigned_long_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut u64) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_unsigned_long_::__new_block_39_unsigned_long(p, FalseType),
        );
        std_shared_ptr_unsigned_long_::__share_this_43_unsigned_long(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_unsigned_long_ {
    pointer_: *mut u64,
    block_: *mut std___control_block,
}
impl std_shared_ptr_unsigned_long_ {
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_unsigned_long_>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_unsigned_long_);
        let other = (other.as_ptr() as *mut std_shared_ptr_unsigned_long_);
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = (this.as_ptr() as *const std_shared_ptr_unsigned_long_);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const std_shared_ptr_unsigned_long_);
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn reset_25_unsigned_long_void(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std_shared_ptr_unsigned_long_);
        {
            temporary!(__tmp_0: std_shared_ptr_unsigned_long_ = ZeroInitialization::zero_init());
            std_shared_ptr_unsigned_long_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_0,
                        std_shared_ptr_unsigned_long_::constructor_3_1(&raw mut __tmp_0, p)
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_39_unsigned_long(
        mut p: *mut u64,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<u64>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_unsigned_long_ =
                            Box::leak(Box::new(<std___pointer_block_unsigned_long_>::zero_init()));
                        std___pointer_block_unsigned_long_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_unsigned_long_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut u64,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_unsigned_long_);
    }
    unsafe fn __share_this_43_unsigned_long(this: LvalueRef<Self>, mut p: *mut u64) {
        let this = (this.as_ptr() as *mut std_shared_ptr_unsigned_long_);
        std_shared_ptr_unsigned_long_::__share_42_unsigned_long_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_unsigned_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_unsigned_long_);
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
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
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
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
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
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
pub struct std___pointer_block_unsigned_long_ {
    pub __base: std___control_block,
    pointer_: *mut u64,
}
impl std___pointer_block_unsigned_long_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_unsigned_long_>(c"St15__pointer_blockImE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_unsigned_long_, __base)
                as *mut std___pointer_block_unsigned_long_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_unsigned_long_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_unsigned_long_, __base)
                as *mut std___pointer_block_unsigned_long_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_unsigned_long_, __base)
                as *mut std___pointer_block_unsigned_long_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_unsigned_long_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_unsigned_long_,
                    __base
                ) as *mut std___pointer_block_unsigned_long_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_unsigned_long_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_unsigned_long_),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_unsigned_long_ {
    unsafe fn upcast(__p: *mut std___pointer_block_unsigned_long_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_unsigned_long_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_unsigned_long_ {
        (derived_ptr!(__p, std___pointer_block_unsigned_long_, __base)
            as *mut std___pointer_block_unsigned_long_)
    }
}
impl Polymorphic for std___pointer_block_unsigned_long_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_unsigned_long_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_unsigned_long_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_unsigned_long_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_unsigned_long_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_unsigned_long_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_unsigned_long_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut u64) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_unsigned_long_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_unsigned_long_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_unsigned_long_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_unsigned_long_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_unsigned_long_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___pointer_block_unsigned_long_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_unsigned_long_ {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_1_1()
    );
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
        LvalueRef::bind(&raw mut u),
        (Box::leak(Box::new((3_usize as u64))) as *mut u64),
    );
    libc::printf(
        c"%zu ".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
            LvalueRef::bind(&raw const u),
        ))
        .as_ptr() as *mut u64)),
    );
    let mut p: *mut usize = (Box::leak(Box::new(4_usize)) as *mut usize);
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
        LvalueRef::bind(&raw mut u),
        (p as *mut usize).cast::<u64>(),
    );
    libc::printf(
        c"%zu ".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
            LvalueRef::bind(&raw const u),
        ))
        .as_ptr() as *mut u64)),
    );
    object!(
        v,
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_3_2(
            (Box::leak(Box::new((5_usize as u64))) as *mut u64)
        )
    );
    libc::printf(
        c"%zu ".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
            LvalueRef::bind(&raw const v),
        ))
        .as_ptr() as *mut u64)),
    );
    object!(
        s,
        std_shared_ptr_unsigned_long_::constructor_3_1(
            (Box::leak(Box::new((6_usize as u64))) as *mut u64)
        )
    );
    std_shared_ptr_unsigned_long_::reset_25_unsigned_long_void(
        LvalueRef::bind(&raw mut s),
        (Box::leak(Box::new((7_usize as u64))) as *mut u64),
    );
    libc::printf(
        c"%zu %ld\n".as_ptr() as *const libc::c_char,
        (*((std_shared_ptr_unsigned_long_::operator_deref(LvalueRef::bind(&raw const s))).as_ptr()
            as *mut u64)),
        (std_shared_ptr_unsigned_long_::use_count(LvalueRef::bind(&raw const s))),
    );
    let mut r: *mut usize =
        (std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::release(LvalueRef::bind(
            &raw mut v,
        )) as *mut u64)
            .cast::<usize>();
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, (*r));
    {
        let __p = r;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
impl CopyAssignable for std_shared_ptr_unsigned_long_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_unsigned_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_unsigned_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_unsigned_long_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
