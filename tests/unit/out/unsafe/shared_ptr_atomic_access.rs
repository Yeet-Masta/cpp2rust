#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_0: std::cell::LazyCell<std_memory_order> =
    std::cell::LazyCell::new(|| unsafe { std_memory_order_seq_cst });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_atomic_std_weak_ptr_int__ {
    pub __base: std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__,
}
impl std_atomic_std_weak_ptr_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_atomic_std_weak_ptr_int__ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_weak_ptr_int__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_atomic_std_shared_ptr_int__ {
    pub __base: std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__,
}
impl std_atomic_std_shared_ptr_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, value: ParameterObject<std_shared_ptr_int_>) {
        let value = value.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_0: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_0,
                    std_shared_ptr_int_::constructor_12(&raw mut __tmp_0, RvalueRef::bind(value))
                )),
            )
        };
    }
}
impl Default for std_atomic_std_shared_ptr_int__ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_shared_ptr_int__ {
                __base: <std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std___control_block_ptr_ {
    __empty: EmptyObject,
}
impl std_less_std___control_block_ptr_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<*mut std___control_block>>,
        b: LvalueRef<Const<*mut std___control_block>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std___control_block_ptr_;
        let a = a.as_ptr() as *const *mut std___control_block;
        let b = b.as_ptr() as *const *mut std___control_block;
        return (*a) < (*b);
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
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_int_::__new_block_40_int(p, FalseType));
        std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this), p);
    }
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_14_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        if std_weak_ptr_int_::expired(LvalueRef::bind(&raw const (*other))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_weak_ptr =
                        Box::leak(Box::new(<std_bad_weak_ptr>::zero_init()));
                    std_bad_weak_ptr::constructor_1(__p);
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        std___control_block::acquire((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).pointer_).write(std::ptr::null_mut());
        (&raw mut (*this).block_).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn owner_before_36_int(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        return {
            temporary!(__tmp_1: std_less_std___control_block_ptr_ = ZeroInitialization::zero_init());
            {
                let _a: *const *mut std___control_block = &(*this).block_;
                let _b: *const *mut std___control_block = &(*other).block_;
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_1 = <std_less_std___control_block_ptr_>::default()))),
                    ),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            }
        };
    }
    unsafe fn __new_block_40_int(mut p: *mut i32, mut _a1: FalseType) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_int_ =
                        Box::leak(Box::new(<std___pointer_block_int_>::zero_init()));
                    std___pointer_block_int_::constructor_1(__p, p);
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
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
    }
    unsafe fn __share_this_44_int(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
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
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        {
            temporary!(__tmp_2: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_10(
                            &raw mut __tmp_2,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_3: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_3,
                        std_shared_ptr_int_::constructor_12(
                            &raw mut __tmp_3,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_weak_ptr_int_ {
    pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_weak_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_weak_ptr_int_>) {
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_int_>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_weak_ptr_int_;
        return if ((*this).block_).is_null() {
            0_i64
        } else {
            (*(*this).block_).uses
        };
    }
    pub unsafe fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_weak_ptr_int_;
        return (std_weak_ptr_int_::use_count(LvalueRef::bind(this))) == (0_i64);
    }
    pub unsafe fn lock(this: LvalueRef<Const<Self>>, __return: *mut std_shared_ptr_int_) {
        let this = this.as_ptr() as *const std_weak_ptr_int_;
        if std_weak_ptr_int_::expired(LvalueRef::bind(this)) {
            (__return).write(<std_shared_ptr_int_>::default());
        } else {
            std_shared_ptr_int_::constructor_14_2(__return, LvalueRef::bind(&(*this)));
        };
        return;
    }
}
impl Destructible for std_weak_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        std___control_block::release_weak((*this).block_);
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_weak_ptr_int_>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        {
            temporary!(__tmp_4: std_weak_ptr_int_ = ZeroInitialization::zero_init());
            std_weak_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_4,
                        std_weak_ptr_int_::constructor_5(&raw mut __tmp_4, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_weak_ptr {
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_weak_ptr, __base) as *mut std_bad_weak_ptr;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_weak_ptr::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_weak_ptr,
                __base
            ) as *const std_bad_weak_ptr))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_weak_ptr,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_weak_ptr {
    unsafe fn delete_virtual(__p: *mut std_bad_weak_ptr) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_ptr() as *mut std_bad_weak_ptr;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_weak_ptr;
        return c"bad_weak_ptr".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_weak_ptr;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_weak_ptr;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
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
            (*block).uses = ((*block).uses) + (1_i64);
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = ((*block).uses) - (1_i64);
            if ((*block).uses) == (0_i64) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = ((*block).weak_uses) + (1_i64);
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = ((*block).weak_uses) - (1_i64);
            if ((*block).weak_uses) == (0_i64) {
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
pub struct std___pointer_block_int_ {
    pub __base: std___control_block,
    pointer_: *mut i32,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_int_, __base)
                as *mut std___pointer_block_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_int_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_int_,
                __base
            )
                as *mut std___pointer_block_int_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_int_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_int_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_int_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_int_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_int_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_weak_ptr_int_ {}
pub unsafe fn make_shared_1(__return: *mut std_shared_ptr_int_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    let mut p: *mut i32 = Box::leak(Box::new(*args)) as *mut i32;
    std_shared_ptr_int_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_int_;
    let b = b.as_ptr() as *const std_shared_ptr_int_;
    return (std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*a))))
        == (std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn atomic_is_lock_free_3(mut _a0: *const std_shared_ptr_int_) -> bool {
    return false;
}
pub unsafe fn atomic_load_4(__return: *mut std_shared_ptr_int_, mut p: *const std_shared_ptr_int_) {
    std_shared_ptr_int_::constructor_10(__return, LvalueRef::bind(&(*p)));
    return;
}
pub unsafe fn atomic_store_5(
    mut p: *mut std_shared_ptr_int_,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_ptr() as *mut std_shared_ptr_int_;
    std_shared_ptr_int_::swap(LvalueRef::bind(&raw mut (*p)), LvalueRef::bind(value));
}
pub unsafe fn atomic_exchange_6(
    __return: *mut std_shared_ptr_int_,
    mut p: *mut std_shared_ptr_int_,
    value: ParameterObject<std_shared_ptr_int_>,
) {
    let value = value.as_ptr() as *mut std_shared_ptr_int_;
    std_shared_ptr_int_::swap(LvalueRef::bind(&raw mut (*p)), LvalueRef::bind(value));
    std_shared_ptr_int_::constructor_12(__return, RvalueRef::bind(value));
    return;
}
pub unsafe fn atomic_compare_exchange_strong_7(
    mut p: *mut std_shared_ptr_int_,
    mut expected: *mut std_shared_ptr_int_,
    value: ParameterObject<std_shared_ptr_int_>,
) -> bool {
    let value = value.as_ptr() as *mut std_shared_ptr_int_;
    if ({
        let _a: *const std_shared_ptr_int_ = &(*p);
        operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&(*expected)))
    }) && (!(std_shared_ptr_int_::owner_before_36_int(
        LvalueRef::bind(&raw const (*(p).cast_const())),
        LvalueRef::bind(&(*expected)),
    ))) && (!(std_shared_ptr_int_::owner_before_36_int(
        LvalueRef::bind(&raw const (*(expected).cast_const())),
        LvalueRef::bind(&(*p)),
    ))) {
        assign!((*p) = RvalueRef(*value));
        return true;
    }
    assign!((*expected) = *p);
    return false;
}
pub unsafe fn atomic_compare_exchange_weak_explicit_8(
    mut p: *mut std_shared_ptr_int_,
    mut expected: *mut std_shared_ptr_int_,
    value: ParameterObject<std_shared_ptr_int_>,
    mut _a3: std_memory_order,
    mut _a4: std_memory_order,
) -> bool {
    let value = value.as_ptr() as *mut std_shared_ptr_int_;
    return {
        temporary!(__tmp_5: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_5,
                std_shared_ptr_int_::constructor_12(&raw mut __tmp_5, RvalueRef::bind(value))
            );
            atomic_compare_exchange_strong_7(p, expected, ParameterObject::bind(&mut __tmp_5))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    value_: std_weak_ptr_int_,
}
impl std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn store(
        this: LvalueRef<Self>,
        value: ParameterObject<std_weak_ptr_int_>,
        mut _a1: std_memory_order,
    ) {
        let value = value.as_ptr() as *mut std_weak_ptr_int_;
        let this = this.as_ptr() as *mut std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__;
        assign!((*this).value_ = RvalueRef(*value));
    }
    pub unsafe fn load(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_weak_ptr_int_,
        mut _a0: std_memory_order,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__;
        std_weak_ptr_int_::constructor_2(__return, LvalueRef::bind(&(*this).value_));
        return;
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__ {
                value_: <std_weak_ptr_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    value_: std_shared_ptr_int_,
}
impl std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, value: ParameterObject<std_shared_ptr_int_>) {
        let value = value.as_ptr() as *mut std_shared_ptr_int_;
        std_shared_ptr_int_::constructor_12(&raw mut (*this).value_, RvalueRef::bind(value));
    }
    pub unsafe fn compare_exchange_strong_11(
        this: LvalueRef<Self>,
        expected: LvalueRef<std_shared_ptr_int_>,
        value: ParameterObject<std_shared_ptr_int_>,
        mut _a2: std_memory_order,
    ) -> bool {
        let value = value.as_ptr() as *mut std_shared_ptr_int_;
        let this = this.as_ptr() as *mut std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__;
        let expected = expected.as_ptr() as *mut std_shared_ptr_int_;
        if std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__holds(
            LvalueRef::bind((this).cast_const()),
            LvalueRef::bind(expected),
        ) {
            assign!((*this).value_ = RvalueRef(*value));
            return true;
        }
        assign!((*expected) = (*this).value_);
        return false;
    }
    unsafe fn __holds(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        return (!(std_shared_ptr_int_::owner_before_36_int(
            LvalueRef::bind(&raw const (*this).value_),
            LvalueRef::bind(other),
        ))) && (!(std_shared_ptr_int_::owner_before_36_int(
            LvalueRef::bind(&raw const (*other)),
            LvalueRef::bind(&(*this).value_),
        ))) && ((std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__pointer_18_int(
            LvalueRef::bind(&(*this).value_),
        ))
            == (std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::__pointer_18_int(
                LvalueRef::bind(other),
            )));
    }
    unsafe fn __pointer_18_int(p: LvalueRef<Const<std_shared_ptr_int_>>) -> *const ::libc::c_void {
        let p = p.as_ptr() as *const std_shared_ptr_int_;
        return std_shared_ptr_int_::get(LvalueRef::bind(&raw const (*p))) as *const ::libc::c_void;
    }
}
impl Default for std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__ {
                value_: <std_shared_ptr_int_>::default(),
            }
        }
    }
}
pub unsafe fn functions_11() {
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = 3);
            make_shared_1(p, RvalueRef::bind(&mut __tmp_6))
        }
    });
    object!(q, std_shared_ptr_int_, |q| atomic_load_4(
        q,
        (&raw mut p as *mut std_shared_ptr_int_).cast_const(),
    ));
    {
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_7, {
                temporary!(__tmp_8 = 4);
                make_shared_1(&raw mut __tmp_7, RvalueRef::bind(&mut __tmp_8))
            });
            atomic_store_5(
                &mut p as *mut std_shared_ptr_int_,
                ParameterObject::bind(&mut __tmp_7),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const q))).as_ptr()
            as *mut i32),
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const p))).as_ptr()
            as *mut i32),
    );
    object!(e, std_shared_ptr_int_::constructor_10(LvalueRef::bind(&q)));
    {
        temporary!(__tmp_9: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_9,
                    std_shared_ptr_int_::constructor_10(&raw mut __tmp_9, LvalueRef::bind(&q))
                );
                atomic_compare_exchange_strong_7(
                    &mut p as *mut std_shared_ptr_int_,
                    &mut e as *mut std_shared_ptr_int_,
                    ParameterObject::bind(&mut __tmp_9),
                )
            }) as i32,
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const e))).as_ptr()
            as *mut i32),
    );
    assign!(e = p);
    {
        temporary!(__tmp_10: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_10,
                    std_shared_ptr_int_::constructor_10(&raw mut __tmp_10, LvalueRef::bind(&q))
                );
                let _arg3: std_memory_order =
                    *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0);
                let _arg4: std_memory_order =
                    *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0);
                atomic_compare_exchange_weak_explicit_8(
                    &mut p as *mut std_shared_ptr_int_,
                    &mut e as *mut std_shared_ptr_int_,
                    ParameterObject::bind(&mut __tmp_10),
                    _arg3,
                    _arg4,
                )
            }) as i32,
        )
    };
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(
                &(*(temporary!(__tmp_11, {
                    temporary!(__tmp_12, {
                        temporary!(__tmp_13 = 9);
                        make_shared_1(&raw mut __tmp_12, RvalueRef::bind(&mut __tmp_13))
                    });
                    atomic_exchange_6(
                        &raw mut __tmp_11,
                        &mut p as *mut std_shared_ptr_int_,
                        ParameterObject::bind(&mut __tmp_12),
                    )
                }))),
            )))
            .as_ptr() as *mut i32),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(&raw const p))).as_ptr()
            as *mut i32),
        atomic_is_lock_free_3((&raw mut p as *mut std_shared_ptr_int_).cast_const()) as i32,
    );
}
pub unsafe fn objects_12() {
    let mut w: std_atomic_std_weak_ptr_int__ = <std_atomic_std_weak_ptr_int__>::default();
    let _dtor_w = DestroyGuard::new(&raw mut w);
    object!(p, std_shared_ptr_int_, |p| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = 3);
            make_shared_1(p, RvalueRef::bind(&mut __tmp_14))
        }
    });
    {
        temporary!(__tmp_15: std_weak_ptr_int_ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut w.__base;
            temporary!(
                __tmp_15,
                std_weak_ptr_int_::constructor_4_1(&raw mut __tmp_15, LvalueRef::bind(&p))
            );
            std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::store(
                LvalueRef::bind(__object),
                ParameterObject::bind(&mut __tmp_15),
                *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0),
            )
        }
    };
    {
        temporary!(__tmp_17: std_weak_ptr_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            *((std_shared_ptr_int_::operator_deref(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_16,
                    std_weak_ptr_int_::lock(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_17,
                                std___cpp2rust_atomic_smart_pointer_std_weak_ptr_int__::load(
                                    LvalueRef::bind(&raw const w.__base),
                                    &raw mut __tmp_17,
                                    *std::cell::LazyCell::force_mut(
                                        &mut *&raw mut memory_order_seq_cst_0
                                    ),
                                )
                            )))
                        ),
                        &raw mut __tmp_16,
                    )
                ))),
            )))
            .as_ptr() as *mut i32),
        )
    };
    object!(s, std_atomic_std_shared_ptr_int__, |s| {
        temporary!(__tmp_18: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        std_atomic_std_shared_ptr_int__::constructor_3(
            s,
            ParameterObject::bind(temporary!(
                __tmp_18,
                std_shared_ptr_int_::constructor_10(&raw mut __tmp_18, LvalueRef::bind(&p))
            )),
        )
    });
    object!(e, std_shared_ptr_int_::constructor_10(LvalueRef::bind(&p)));
    {
        temporary!(__tmp_19: std_shared_ptr_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %ld\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut s.__base;
                temporary!(
                    __tmp_19,
                    std_shared_ptr_int_::constructor_2(&raw mut __tmp_19, std::ptr::null_mut())
                );
                std___cpp2rust_atomic_smart_pointer_std_shared_ptr_int__::compare_exchange_strong_11(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut e),
                    ParameterObject::bind(&mut __tmp_19),
                    *std::cell::LazyCell::force_mut(&mut *&raw mut memory_order_seq_cst_0),
                )
            }) as i32,
            std_shared_ptr_int_::use_count(LvalueRef::bind(&raw const p)),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    functions_11();
    objects_12();
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_int_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_weak_ptr_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const memory_order_seq_cst_0);
}
