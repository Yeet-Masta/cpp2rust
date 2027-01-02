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
pub struct anon_0 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_0,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
    object: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> >  ;
    let object =  object.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ;
    (*f).call(LvalueRef::bind(&mut (*(*object))));
    return;
}
pub unsafe fn __invoke_2(f: RvalueRef<Option<unsafe fn(u64)>>, args: RvalueRef<u64>) {
    let f = f.as_ptr() as *mut Option<unsafe fn(u64)>;
    let args = args.as_ptr() as *mut u64;
    {
        (*f).unwrap()(*args);
        return;
    }
}
pub unsafe fn __invoke_3(
    f: RvalueRef<Option<unsafe fn(LvalueRef<std_future_void_>)>>,
    args: RvalueRef<*mut std_future_void_>,
) {
    let f = f.as_ptr() as *mut Option<unsafe fn(LvalueRef<std_future_void_>)>;
    let args = args.as_ptr() as *mut *mut std_future_void_;
    {
        (*f).unwrap()(LvalueRef::bind(*args));
        return;
    }
}
pub unsafe fn __invoke_4(f: LvalueRef<Option<unsafe fn(u64) -> u64>>, args: RvalueRef<i32>) -> u64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(u64) -> u64>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).unwrap()((*args) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(f: RvalueRef<Option<unsafe fn(u64) -> u64>>, args: RvalueRef<i32>) -> u64 {
    let f = f.as_ptr() as *mut Option<unsafe fn(u64) -> u64>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).unwrap()((*args) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
    args: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
) {
    let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> >  ;
    let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ;
    {
        {
            {
                __cpp2rust_invoke_memfun_deref_1(RvalueRef::bind(f), RvalueRef::bind(args));
                return;
            }
        }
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
impl std_function_unsigned_long__unsigned_long__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: Option<unsafe fn(u64) -> u64>) {
        (&raw mut (*this).callable_).write(
            std_function_unsigned_long__unsigned_long__::make_17_unsigned_long__ref__unsigned_long_(
                f,
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_unsigned_long__unsigned_long__ {
    callable_: *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_,
}
impl std_function_unsigned_long__unsigned_long__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: u64) -> u64 {
        let this = this.as_ptr() as *const std_function_unsigned_long__unsigned_long__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_unsigned_long__unsigned_long_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_unsigned_long__ref__unsigned_long_(
        f: Option<unsafe fn(u64) -> u64>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
        {}
        return {
            temporary!(__tmp_0: Option<unsafe fn(u64 ,) -> u64 > = ZeroInitialization::zero_init());
            base_ptr!(
                {
                    let __p: *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  = Box::leak(Box::new(<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >::zero_init()));
                    std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::constructor_2(__p, RvalueRef::bind(temporary!(__tmp_0 = f ) )) ;
                    __p
                },
                __base
            ) as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_
        };
    }
}
impl Destructible for std_function_unsigned_long__unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_unsigned_long__unsigned_long__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable>,
}
pub struct std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
        u64,
    ) -> u64,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable =
        std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>(
                c"St24__cpp2rust_callable_baseImJmEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
        __a0: u64,
    ) -> u64 {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_) {
        let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_
{
    pub __base: std___cpp2rust_callable_base_unsigned_long__unsigned_long_,
    f_: Option<unsafe fn(u64) -> u64>,
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable = std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(c"St19__cpp2rust_callableIPFmmEmJmEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_  , std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_  , std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_  , std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base) as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>,
        __a0: u64,
    ) -> u64 {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  , __base) as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  , __base) as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  , __base) as *const std___cpp2rust_callable_base_unsigned_long__unsigned_long_  ), )
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_,
    ) {
        let __p = base_ptr!(__p, __base)
            as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        let __p = base_ptr!(__p, __base)
            as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<Option<unsafe fn(u64) -> u64>>>,
    ) {
        let f = f.as_ptr() as *const Option<unsafe fn(u64) -> u64>;
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_1(
            &raw mut (*this).__base,
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Option<unsafe fn(u64) -> u64>>) {
        let f = f.as_ptr() as *mut Option<unsafe fn(u64) -> u64>;
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_1(
            &raw mut (*this).__base,
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: u64) -> u64 {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        {
            return ((*this).f_).unwrap()(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  = Box::leak(Box::new(<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >::zero_init()));
                std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::constructor_1(__p, LvalueRef::bind(& ( ( * this ) . f_ ) )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_unsigned_long__unsigned_long_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        return LvalueRef::bind(
            (type_info_of_7(c"PFmmE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  ;
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__unsigned_long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
    ) {
        let first = first.as_ptr() as *mut u64;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__unsigned_long_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: u64,
}
impl std___cpp2rust_tuple_elements_0__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut std_future_void_>,
    ) {
        let first = first.as_ptr() as *mut *mut std_future_void_;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut std_future_void_,
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >, ) { let first =  first.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; _ = <std___cpp2rust_tuple_elements_1_ >::default() ; (&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub __base : EmptyBase< std___cpp2rust_tuple_elements_1_ > , pub element : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__unsigned_long_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
) -> LvalueRef<*mut std_future_void_> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_;
    return LvalueRef::bind(&mut (*elements).element);
}pub unsafe fn __cpp2rust_element_12 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >{
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__unsigned_long_>>,
) -> LvalueRef<Const<u64>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__unsigned_long_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
    >,
) -> LvalueRef<Const<*mut std_future_void_>> {
    let elements = elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___;
    return LvalueRef::bind(&(*elements).element);
}pub unsafe fn __cpp2rust_element_15 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) -> LvalueRef<Const<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >>{
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
impl std_tuple_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_unsigned_long_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<u64>) {
        let values = values.as_ptr() as *mut u64;
        std___cpp2rust_tuple_elements_0__unsigned_long_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_unsigned_long__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_unsigned_long_ {
    pub __elements: std___cpp2rust_tuple_elements_0__unsigned_long_,
}
impl std_tuple_unsigned_long_ {
    unsafe fn __assign_28_unsigned_long_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_unsigned_long_>>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_unsigned_long_;
        let other = other.as_ptr() as *const std_tuple_unsigned_long_;
        (*((__cpp2rust_element_8(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut u64)) = *((__cpp2rust_element_13(LvalueRef::bind(&(*other).__elements)))
            .as_ptr() as *const u64);
    }
    unsafe fn __assign_moved_30_unsigned_long_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_unsigned_long_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_unsigned_long_;
        let other = other.as_ptr() as *mut std_tuple_unsigned_long_;
        (*((__cpp2rust_element_8(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut u64)) = *((__cpp2rust_element_8(LvalueRef::bind(&mut (*other).__elements)))
            .as_ptr() as *mut u64);
    }
}
impl CopyAssignable for std_tuple_unsigned_long_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_unsigned_long_>>,
    ) -> LvalueRef<std_tuple_unsigned_long_> {
        let this = this.as_ptr() as *mut std_tuple_unsigned_long_;
        let other = other.as_ptr() as *const std_tuple_unsigned_long_;
        std_tuple_unsigned_long_::__assign_28_unsigned_long_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_unsigned_long_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_unsigned_long_>,
    ) -> LvalueRef<std_tuple_unsigned_long_> {
        let this = this.as_ptr() as *mut std_tuple_unsigned_long_;
        let other = other.as_ptr() as *mut std_tuple_unsigned_long_;
        std_tuple_unsigned_long_::__assign_moved_30_unsigned_long_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_std_reference_wrapper_std_future_void___ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std_future_void_>) {
        let values = values.as_ptr() as *mut *mut std_future_void_;
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_reference_wrapper_std_future_void____unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_reference_wrapper_std_future_void___ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___,
}
impl std_tuple_std_reference_wrapper_std_future_void___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
    unsafe fn __assign_28_class_std_reference_wrapper_class_std_future_void____0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_std_future_void___>>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        let other = other.as_ptr() as *const std_tuple_std_reference_wrapper_std_future_void___;
        (*((__cpp2rust_element_9(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut *mut std_future_void_)) =
            *((__cpp2rust_element_14(LvalueRef::bind(&(*other).__elements))).as_ptr()
                as *const *mut std_future_void_);
    }
    unsafe fn __assign_moved_30_class_std_reference_wrapper_class_std_future_void____0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        let other = other.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        (*((__cpp2rust_element_9(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut *mut std_future_void_)) =
            *((__cpp2rust_element_9(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                as *mut *mut std_future_void_);
    }
}
impl CopyAssignable for std_tuple_std_reference_wrapper_std_future_void___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_std_future_void___>>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_std_future_void___> {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        let other = other.as_ptr() as *const std_tuple_std_reference_wrapper_std_future_void___;
        std_tuple_std_reference_wrapper_std_future_void___::__assign_28_class_std_reference_wrapper_class_std_future_void____0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_std_reference_wrapper_std_future_void___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_std_future_void___> {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        let other = other.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
        std_tuple_std_reference_wrapper_std_future_void___::__assign_moved_30_class_std_reference_wrapper_class_std_future_void____0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >, ) { let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr__unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { unsafe fn __assign_28_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; ( * ((__cpp2rust_element_12 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ ) ) =   * ((__cpp2rust_element_15 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ )   ;
} unsafe fn __assign_moved_30_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; ( * ((__cpp2rust_element_12 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ ) ) =   * ((__cpp2rust_element_12 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ )   ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; let other =  other.as_ptr() as *const std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__assign_28_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ > { let this =  this.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; let other =  other.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__assign_moved_30_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn get_16(t: LvalueRef<std_tuple_unsigned_long_>) -> LvalueRef<u64> {
    let t = t.as_ptr() as *mut std_tuple_unsigned_long_;
    return LvalueRef::bind(
        (__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut u64,
    );
}
pub unsafe fn get_17(
    t: LvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
) -> LvalueRef<*mut std_future_void_> {
    let t = t.as_ptr() as *mut std_tuple_std_reference_wrapper_std_future_void___;
    return LvalueRef::bind(
        (__cpp2rust_element_9(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut *mut std_future_void_,
    );
}
pub unsafe fn get_18(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_10(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
pub unsafe fn get_19(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_11(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}pub unsafe fn get_20 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >{
    let t =  t.as_ptr() as *mut std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ;
    return LvalueRef ::bind (  (__cpp2rust_element_12 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__   ) ;
}
pub type std_memory_order = u32;
pub const std_memory_order_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_memory_order_release: std_memory_order = 3;
pub const std_memory_order_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_memory_order_seq_cst: std_memory_order = 5;
pub unsafe fn __cpp2rust_clear_padding_21(_a0: LvalueRef<bool>) {
    let _a0 = _a0.as_ptr() as *mut bool;
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<bool>) {
        let value = value.as_ptr() as *mut bool;
        std___cpp2rust_atomic_object_bool_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub unsafe fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_bool_::__object(
            LvalueRef::bind(&raw const (*this).__base),
        ));
    }
    pub unsafe fn exchange(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        mut _a1: std_memory_order,
    ) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__;
        return ::libcc2rs::atomic_exchange_unsafe(
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(
                &raw const (*this).__base,
            )),
            value,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_atomic_object_bool_ {
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<bool>) {
        let value = value.as_ptr() as *mut bool;
        (&raw mut (*this).value_).write(*value);
        {
            __cpp2rust_clear_padding_21(LvalueRef::bind(&mut (*this).value_));
        }
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut bool {
        let this = this.as_ptr() as *const std___cpp2rust_atomic_object_bool_;
        return &mut (*(&raw const (*this).value_).cast_mut()) as *mut bool;
    }
}
#[repr(C)]
#[derive(
    TypeTraits,
    Copy,
    Clone,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct std_atomic_bool_ {
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl std_atomic_bool_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: bool) {
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: EmptyObject,
}
pub static mut _1_24: libcc2rs::LazyStatic<std___cpp2rust_placeholder_1_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(u64 ,) -> u64 > , bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound =  bound.as_ptr() as *const std___cpp2rust_placeholder_1_  ; (&raw mut (*this).f_).write(f ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { pub __base : EmptyBase< std___cpp2rust_bind_result_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___void_ > , f_ : Option<unsafe fn(u64 ,) -> u64 > , bound_ : std_tuple_std___cpp2rust_placeholder_1__ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> u64 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i32  ; return std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___struct_std___cpp2rust_placeholder_1____0_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0_ , args: RvalueRef<i32 >, ) -> u64 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_placeholder_1__ = & mut ( * self_ ) . bound_ ;
;
;
{ return __invoke_4 ( LvalueRef ::bind ( & mut ( ( * self_ ) . f_ ) ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_18 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn __cpp2rust_nth_argument_25(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_25(RvalueRef::bind(args))).as_ptr() as *mut i32
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_deduced {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { }pub unsafe fn bind_26 ( f : Option<unsafe fn(u64 ,) -> u64 > , args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__{
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , LvalueRef::bind(args )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_unsigned_long_ {
    __empty: EmptyObject,
}
impl std_default_delete_unsigned_long_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut u64) {
        let this = this.as_ptr() as *const std_default_delete_unsigned_long_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<u64>()) > (0_usize), "sizeof(T) > 0");;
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
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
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
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut u64) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_  ;
        let mut deleter: std_default_delete_unsigned_long_ =
            <std_default_delete_unsigned_long_>::default();
        std_default_delete_unsigned_long_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this =  this.as_ptr() as *mut std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_  ;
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
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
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
        let this = this.as_ptr()
            as *const std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut u64) {
        let this =
            this.as_ptr() as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__;
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset(
            LvalueRef::bind(&raw mut (*this).data_),
            p,
        );
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut u64 = (*this).data_.pointer_;
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_void_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_void__::__new_block_39_class_std___cpp2rust_future_state_void_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_void__::__share_this_43_class_std___cpp2rust_future_state_void_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_void__ {
    pointer_: *mut std___cpp2rust_future_state_void_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_void_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_class_std___cpp2rust_future_state_void_(
        mut p: *mut std___cpp2rust_future_state_void_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_void_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_void__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_void__>::zero_init(),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_void__::constructor_1(__p, p);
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
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_void_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
    }
    unsafe fn __share_this_43_class_std___cpp2rust_future_state_void_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_void_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std_shared_ptr_std___cpp2rust_future_state_void__::__share_42_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_1: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                            &raw mut __tmp_1,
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
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_2: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_2,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                            &raw mut __tmp_2,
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
impl Default for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_void__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_unsigned_long_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__new_block_39_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_this_43_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( LvalueRef::bind(this ) , p , ) ;
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut p: *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        (&raw mut (*this).pointer_)
            .write(base_ptr!(p, __base) as *mut std___cpp2rust_future_state_unsigned_long_);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__new_block_39_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_this_43_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pointer_: *mut std___cpp2rust_future_state_unsigned_long_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    ) {
        let other =
            other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let other =
            other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        let other =
            other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_unsigned_long_> {
        let this =
            this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_future_state_unsigned_long_ {
        let this =
            this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        return !(((*this).pointer_).is_null());
    }
    pub unsafe fn reset_25_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        {
            temporary!(__tmp_3: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_3,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_3_1(
                            &raw mut __tmp_3,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn reset_25_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        {
            temporary!(__tmp_4: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_4,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_3_2(
                            &raw mut __tmp_4,
                            p
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    unsafe fn __new_block_39_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        mut p : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >::zero_init()));
                    std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::constructor_1(__p, p ) ;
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
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __new_block_39_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        mut p : *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(  ( ::std::mem::size_of::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() ) > ( 0_usize )   , "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >::zero_init()));
                    std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::constructor_1(__p, p ) ;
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
                        let __p = base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
    }
    unsafe fn __share_42_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
    }
    unsafe fn __share_this_43_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_42_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
    unsafe fn __share_this_43_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        this: LvalueRef<Self>,
        mut p : *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_42_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        let other =
            other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        {
            temporary!(__tmp_5: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_5,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_9(
                            &raw mut __tmp_5,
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
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        let other =
            other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        {
            temporary!(__tmp_6: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_6,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                            &raw mut __tmp_6,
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
impl Default for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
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
pub struct std___pointer_block_std___cpp2rust_future_state_void__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_void_,
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIvEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_void__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_void__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_void__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_void__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_void__,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_void__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_void_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_void__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_void__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_void__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ , }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(c"St15__pointer_blockISt22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub __base : std___control_block , pointer_ : *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ , }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateImSt21__cpp2rust_async_callImPFmmEJiEEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, | unsafe { std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base) as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ), ) },deleter: |__this, __a0,| unsafe { std___control_block::deleter(LvalueRef::bind( __this.as_ptr() as *mut std___control_block  ), __a0,) },}; pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  , __base) as *mut std___control_block  ), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ) { let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>) { let __p =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; let __p =  base_ptr!(__p, __base) as *mut std___control_block  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ , ) { std___control_block::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(p ); } pub unsafe fn dispose ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; { let __p = ( * this ) . pointer_ ; if !__p.is_null() { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  ; std___control_block::constructor_3(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); (&raw mut (*this).pointer_).write(( * _a0 ) . pointer_ ); } }
impl std_shared_ptr_std___cpp2rust_future_state_void__ {}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {}
pub unsafe fn make_shared_27(__return: *mut std_shared_ptr_std___cpp2rust_future_state_void__) {
    let mut p: *mut std___cpp2rust_future_state_void_ = {
        let __p: *mut std___cpp2rust_future_state_void_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_void_>::zero_init()));
        std___cpp2rust_future_state_void_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_28(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
    return !(std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_29(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
    return !(std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_ne_30(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_void__;
    return std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind(
        &raw const (*p),
    ));
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_7: std_error_condition = ZeroInitialization::zero_init());
            *(temporary!(__tmp_7 = make_error_condition_32(e,)))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_33()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_33()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_34()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_34()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_condition_32(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_33()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_35(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_36(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_code;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _code: i32 = std_error_code::value(LvalueRef::bind(&raw const (*a)));
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(__object),
            _code,
            LvalueRef::bind(b),
        )
    }) || ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*b),
        )))
        .as_ptr() as *const std_error_category));
        let _condition: i32 = std_error_condition::value(LvalueRef::bind(&raw const (*b)));
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(__object),
            LvalueRef::bind(a),
            _condition,
        )
    });
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_code;
    let b = b.as_ptr() as *const std_error_condition;
    return !({
        let _a: *const std_error_code = a;
        operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_8: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_8 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_35(LvalueRef::bind(&mut __tmp_8), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_9 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_9,
                (0..).take_while(|&i| *(__tmp_9).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_10 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_10,
                (0..).take_while(|&i| *(__tmp_10).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_33()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_33() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_38);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_38)).__base);
}
pub unsafe fn system_category_34() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_39);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_39)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_11,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_11,)
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_12 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_13,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_13,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_14 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_15 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_38: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_38,
                )))
            });
            __static
        }
    });
static mut category_39: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_39,
                )))
            });
            __static
        }
    });
pub unsafe fn __cpp2rust_check_thread_40(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_33()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_defer_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        __cpp2rust_check_thread_40(libc::pthread_mutex_lock(
            &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t,
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_mutex;
        return (libc::pthread_mutex_trylock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t))
            == (0);
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_unlock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = this.as_ptr() as *mut std_mutex;
        return &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t;
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_destroy(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_exit_action {
    pub __vptr: VPtr<std___cpp2rust_thread_exit_action_VTable>,
    pub next: *mut std___cpp2rust_thread_exit_action,
}
pub struct std___cpp2rust_thread_exit_action_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_exit_action, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_exit_action),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_exit_action),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_exit_action>),
}
impl std___cpp2rust_thread_exit_action {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable =
        std___cpp2rust_thread_exit_action_VTable {
            __type: TypeInfo::of::<std___cpp2rust_thread_exit_action>(
                c"St29__cpp2rust_thread_exit_action",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            run: |__this| pure_virtual_call(),
        };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_exit_action))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_exit_action {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_exit_action) {
        let __p = __p as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_exit_action;
        let __p = __p as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_action>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_exit_action;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        (&raw mut (*this).next).write((*_a0).next);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        (&raw mut (*this).next).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    pub __base: std___cpp2rust_thread_exit_action,
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable = std___cpp2rust_thread_exit_action_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(c"St27__cpp2rust_thread_exit_callIZNSt18__cpp2rust_promiseIvE21finish_at_thread_exitEvEUlvE_E"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_exit_action  , std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base) as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  ), ) },};
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__,
            __base
        )
            as *mut std___cpp2rust_thread_exit_action))
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_exit_action;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_exit_action::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        (*this).f_.call();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        std___cpp2rust_thread_exit_action::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__;
        std___cpp2rust_thread_exit_action::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_exit_actions {
    pub first: *mut std___cpp2rust_thread_exit_action,
}
impl std___cpp2rust_thread_exit_actions {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std___cpp2rust_thread_exit_actions {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_thread_exit_actions;
        'loop_: while !(((*this).first).is_null()) {
            let mut action: *mut std___cpp2rust_thread_exit_action = (*this).first;
            (*this).first = (*action).next;
            std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(&raw mut (*action)));
            {
                let __p = action;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_thread_exit_action;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for std___cpp2rust_thread_exit_actions {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_thread_exit_actions {
                first: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn __cpp2rust_at_thread_exit_41(mut f: FnPtr<fn()>) {
    &mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_42);
    let mut action: *mut std___cpp2rust_thread_exit_action = base_ptr!(
        {
            let __p: *mut std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ = Box::leak(
                Box::new(<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>::zero_init()),
            );
            std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::constructor_1(
                __p,
                RvalueRef::bind(&mut f),
            );
            __p
        },
        __base
    )
        as *mut std___cpp2rust_thread_exit_action;
    (*action).next = (*&mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_42)).first;
    (*&mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_42)).first = action;
}
static mut actions_42: libcc2rs::LazyThreadLocal<Box<std___cpp2rust_thread_exit_actions>> =
    libcc2rs::LazyThreadLocal::new(|| unsafe {
        {
            let __static: Box<std___cpp2rust_thread_exit_actions> =
                Box::new(<std___cpp2rust_thread_exit_actions>::default());
            libcc2rs::register_thread_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **libcc2rs::LazyThreadLocal::get(&raw mut actions_42),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_mutex_ {
    mutex_: *mut std_mutex,
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_40(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_40(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_condition_variable {
    cond_: ::libc::pthread_cond_t,
}
impl std_condition_variable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cond_).write(std::mem::zeroed());
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_signal(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_broadcast(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        libc::pthread_cond_wait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = this.as_ptr() as *mut std_condition_variable;
        return &mut (*this).cond_ as *mut ::libc::pthread_cond_t;
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_destroy(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        f: Option<unsafe fn(u64)>,
        values: RvalueRef<u64>,
    ) {
        let values = values.as_ptr() as *mut u64;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(f);
        std_tuple_unsigned_long_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    pub __base: std___cpp2rust_thread_main,
    f_: Option<unsafe fn(u64)>,
    args_: std_tuple_unsigned_long_,
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(
            c"St22__cpp2rust_thread_callIPFvmEJmEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
                __base
            )
                as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
                __base
            )
                as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
                __base
            )
                as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_, __base) as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
        std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::call_3_0(
            LvalueRef::bind(this),
            <std___cpp2rust_indices_0_>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_;
        {
            let _f: *mut Option<unsafe fn(u64)> = &mut ((*this).f_);
            let _args: *mut u64 =
                (get_16(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut u64;
            __invoke_2(RvalueRef::bind(_f), RvalueRef::bind(_args))
        };
    }
}
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { pub unsafe fn constructor_1_1(this: *mut Self, f: Option<unsafe fn(LvalueRef<std_future_void_ >,)> , values: RvalueRef<*mut std_future_void_ >, ) { let values =  values.as_ptr() as *mut *mut std_future_void_  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); (&raw mut (*this).f_).write(f ); std_tuple_std_reference_wrapper_std_future_void___::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___
{
    pub __base: std___cpp2rust_thread_main,
    f_: Option<unsafe fn(LvalueRef<std_future_void_>)>,
    args_: std_tuple_std_reference_wrapper_std_future_void___,
}
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(c"St22__cpp2rust_thread_callIPFvRSt6futureIvEEJSt17reference_wrapperIS1_EEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base) as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base) as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base) as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base) as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); (&raw mut (*this).f_).write(  ( * _a0 ) . f_   ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); (&raw mut (*this).f_).write(  ( * _a0 ) . f_   ); std_tuple_std_reference_wrapper_std_future_void___::constructor_5(&raw mut (*this).args_, RvalueRef::bind(& mut ( * _a0 ) . args_ )) ;
} unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  ;   { let _f: *mut Option<unsafe fn(LvalueRef<std_future_void_ >,)>  = & mut ( ( * this ) . f_ ) ; let _args: *mut *mut std_future_void_  =  (get_17 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std_future_void_   ; __invoke_3 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >, values: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >, ) { let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> >  ; let values =  values.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub __base : std___cpp2rust_thread_main , f_ : MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > , args_ : std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEEFvvEJPS5_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base) as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ), ) },}; pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  , __base) as *mut std___cpp2rust_thread_main  ), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ; std___cpp2rust_thread_main::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); (&raw mut (*this).args_).write(( * _a0 ) . args_ ); } unsafe fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  ;   { let _f: *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> >  = & mut ( * this ) . f_ ; let _args: *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  =  (get_20 ( LvalueRef ::bind ( & mut ( * this ) . args_ ) , ) ).as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__   ; __invoke_6 ( RvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args ) , ) }   ;
} }
pub unsafe fn __cpp2rust_run_thread_43(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        f: Option<unsafe fn(u64)>,
        args: RvalueRef<u64>,
    ) {
        let args = args.as_ptr() as *mut u64;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ >::zero_init())); std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::constructor_1_1(__p, f , RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_43 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        f: Option<unsafe fn(LvalueRef<std_future_void_>)>,
        args: RvalueRef<*mut std_future_void_>,
    ) {
        let args = args.as_ptr() as *mut *mut std_future_void_;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ >::zero_init())); std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::constructor_1_1(__p, f , RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_43 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
impl std_thread {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
        args: RvalueRef<*mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        let f =  f.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> >  ;
        let args =  args.as_ptr() as *mut *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >::zero_init())); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_1_1(__p, RvalueRef::bind(f ), RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_43 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_44(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_ne_45(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_eq_44(_a, b)
    });
}
pub unsafe fn operator_lt_46(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) < (b.thread_);
}
pub unsafe fn operator_gt_47(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return {
        let _a: std_thread_id = b;
        operator_lt_46(_a, a)
    };
}
pub unsafe fn operator_le_48(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = b;
        operator_lt_46(_a, a)
    });
}
pub unsafe fn operator_ge_49(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_lt_46(_a, b)
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_44(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_40(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_40(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_future_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_future_category,
                __base
            )
                as *const std___cpp2rust_future_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_future_category,
                    __base
                ) as *const std___cpp2rust_future_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_future_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_future_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_future_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        return c"future".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Broken promise".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"Broken promise".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Future already retrieved".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Future already retrieved".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Promise already satisfied".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Promise already satisfied".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"No associated state".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"No associated state".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
        __return.write(
            std::slice::from_raw_parts(
                c"Unknown error".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"Unknown error".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub unsafe fn future_category_50() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_51);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_51)).__base);
}
pub unsafe fn make_error_code_52(mut e: std_future_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((future_category_50()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_future_error {
    pub __base: std_logic_error,
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_future_error {
    unsafe fn delete_virtual(__p: *mut std_future_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_ptr() as *mut std_future_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub unsafe fn constructor_1(this: *mut Self, mut e: std_future_errc) {
        {
            temporary!(__tmp_18: std_error_code = ZeroInitialization::zero_init());
            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_logic_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_16 = {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"std::future_error: ".as_ptr(),
                            libc::strlen(c"std::future_error: ".as_ptr()),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            &(*temporary!(
                                __tmp_17,
                                std_error_code::message(
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_18 = make_error_code_52(e,))))
                                    ),
                                    &raw mut __tmp_17,
                                )
                            )),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write(make_error_code_52(e));
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_future_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.as_ptr() as *const std_future_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_ptr() as *mut std_future_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub unsafe fn operator_bitand_53(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) & (b as i32)) as std_launch;
}
pub unsafe fn operator_bitor_54(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) | (b as i32)) as std_launch;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_void_ {
    pub __base: std___cpp2rust_future_void_,
}
impl std_future_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        {
            temporary!(__tmp_19: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_void_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_19,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                        &raw mut __tmp_19,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_void_;
        std___cpp2rust_future_void_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn get(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_future_void_;
        std___cpp2rust_future_void_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(RvalueRef::bind(
                &mut (*this).__base.state_
            ))
        );
        std___cpp2rust_future_state_void_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        ));
    }
}
impl MoveAssignable for std_future_void_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_void_>,
    ) -> LvalueRef<std_future_void_> {
        let this = this.as_ptr() as *mut std_future_void_;
        let other = other.as_ptr() as *mut std_future_void_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_void__ =
                &mut (*other).__base.state_;
            assign!((*this).__base.state_ = RvalueRef(*_other))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_future_void_ {
    fn default() -> Self {
        unsafe {
            std_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_unsigned_long_ {
    pub __base: std___cpp2rust_future_unsigned_long_,
}
impl std_future_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let state =
            state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        {
            temporary!(__tmp_20: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_unsigned_long_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_20,
                    std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                        &raw mut __tmp_20,
                        RvalueRef::bind(state)
                    )
                )),
            )
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_unsigned_long_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_unsigned_long_;
        std___cpp2rust_future_unsigned_long_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_future_unsigned_long_;
        std___cpp2rust_future_unsigned_long_::state(LvalueRef::bind(&raw const (*this).__base));
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                RvalueRef::bind(&mut (*this).__base.state_)
            )
        );
        return *((std___cpp2rust_future_state_unsigned_long_::get(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::operator_arrow(
                LvalueRef::bind(&raw const state),
            )),
        )))
        .as_ptr() as *mut u64);
    }
}
impl Default for std_future_unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std_future_unsigned_long_ {
                __base: <std___cpp2rust_future_unsigned_long_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_void_ {
    pub __base: std___cpp2rust_future_void_,
}
impl std_shared_future_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<std_future_void_>) {
        let other = other.as_ptr() as *mut std_future_void_;
        {
            temporary!(__tmp_21: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std___cpp2rust_future_void_::constructor_2(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_21,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                        &raw mut __tmp_21,
                        RvalueRef::bind(&mut (*other).__base.state_)
                    )
                )),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_shared_future_void_;
        std___cpp2rust_future_state_void_::get(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_future_void_::state(LvalueRef::bind(
                &raw const (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_void_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_void_;
        std___cpp2rust_future_void_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_void_;
        std___cpp2rust_future_void_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
impl Default for std_shared_future_void_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_unsigned_long_ {
    pub __base: std___cpp2rust_future_unsigned_long_,
}
impl std_shared_future_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_shared_future_unsigned_long_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_unsigned_long_;
        std___cpp2rust_future_unsigned_long_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_unsigned_long_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_unsigned_long_;
        std___cpp2rust_future_unsigned_long_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
impl Default for std_shared_future_unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_unsigned_long_ {
                __base: <std___cpp2rust_future_unsigned_long_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_void_ {
    pub __base: std___cpp2rust_promise_void_,
}
impl std_promise_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_void_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_promise_void_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_void_>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        let other = other.as_ptr() as *mut std_promise_void_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_void__ =
                &mut (*other).__base.state_;
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(&raw mut (*this).__base.state_),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn set_value(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_future_state_void_::set(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(
                &raw mut (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
        std___cpp2rust_future_base::finish(LvalueRef::bind(
            &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                LvalueRef::bind(&raw const (*this).__base.state_),
            ))
            .__base,
        ));
    }
    pub unsafe fn set_value_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_promise_void_;
        std___cpp2rust_future_state_void_::set(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(
                &raw mut (*this).__base,
            )))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        ));
        std___cpp2rust_promise_void_::finish_at_thread_exit(LvalueRef::bind(
            &raw mut (*this).__base,
        ));
    }
}
impl MoveAssignable for std_promise_void_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_void_>,
    ) -> LvalueRef<std_promise_void_> {
        let this = this.as_ptr() as *mut std_promise_void_;
        let other = other.as_ptr() as *mut std_promise_void_;
        {
            temporary!(__tmp_22: std_promise_void_ = ZeroInitialization::zero_init());
            std_promise_void_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_22,
                        std_promise_void_::constructor_2(&raw mut __tmp_22, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_base {
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    mutex_: std_mutex,
    cond_: std_condition_variable,
    exception_: ExceptionPtr,
    claimed_: bool,
    ready_: bool,
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_future_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_future_base),
    pub __destroy: unsafe fn(*mut std___cpp2rust_future_base),
    pub is_deferred: unsafe fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: unsafe fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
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
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
    pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_future_base))
            .__vptr
            .get()
            .is_deferred;
        __f(this)
    }
    pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_future_base))
            .__vptr
            .get()
            .complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_base) {
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_base;
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        (&raw mut (*this).claimed_).write(false);
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).retrieved_).write(false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        return false;
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
    }
    pub unsafe fn wait(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this));
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn claim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).claimed_ = true;
    }
    pub unsafe fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
    pub unsafe fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).claimed_ = false;
    }
    pub unsafe fn finish(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).ready_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn set_exception(this: LvalueRef<Self>, mut exception: ExceptionPtr) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::claim(LvalueRef::bind(this));
        {
            (*this).exception_ = ::std::mem::take(&mut exception);
        };
    }
    pub unsafe fn abandon(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
            );
            if (*this).claimed_ {
                return;
            }
            (*this).claimed_ = true;
        }
        {
            temporary!(__tmp_24: std_future_error = ZeroInitialization::zero_init());
            temporary!(__tmp_23: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).exception_ = ::std::mem::take(
                    &mut (*(temporary!(
                        __tmp_23 = {
                            temporary!(
                                __tmp_24,
                                std_future_error::constructor_1(
                                    &raw mut __tmp_24,
                                    std_future_errc_broken_promise
                                )
                            );
                            make_exception_ptr_55(ParameterObject::bind(&mut __tmp_24))
                        }
                    ))),
                );
            }
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(this));
    }
    pub unsafe fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).retrieved_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_future_already_retrieved);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).retrieved_ = true;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        if {
            temporary!(__tmp_25: ExceptionPtr = ZeroInitialization::zero_init());
            ((*this).exception_) != (*temporary!(__tmp_25 = ExceptionPtr::default()))
        } {
            libcc2rs::rethrow_exception((*this).exception_.clone());
        }
    }
}
impl Destructible for std___cpp2rust_future_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_void_ {
    pub __base: std___cpp2rust_future_base,
}
impl std___cpp2rust_future_state_void_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_void_>(
            c"St23__cpp2rust_future_stateIvE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_void_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_void_, __base)
                as *mut std___cpp2rust_future_state_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_void_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_void_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    pub unsafe fn set(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
    }
    pub unsafe fn get(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_void_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_void_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_state_unsigned_long_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__,
}
impl std___cpp2rust_future_state_unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_unsigned_long_>(
            c"St23__cpp2rust_future_stateImE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_unsigned_long_, __base)
                as *mut std___cpp2rust_future_state_unsigned_long_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_unsigned_long_, __base)
                as *mut std___cpp2rust_future_state_unsigned_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_unsigned_long_, __base)
                as *mut std___cpp2rust_future_state_unsigned_long_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_unsigned_long_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_unsigned_long_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_unsigned_long_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_unsigned_long_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_unsigned_long_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<u64> {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(&raw mut (*this).__base));
        std___cpp2rust_future_base::rethrow(LvalueRef::bind(&raw const (*this).__base));
        return LvalueRef ::bind ( & mut ( * ((std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . value_ ) , ) ).as_ptr() as *mut u64 ) ) ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_future_state_unsigned_long_::__VTABLE_0,
        ));
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::construct(
            &raw mut (*this).value_,
        );
    }
    pub unsafe fn set_1_unsigned_long(this: LvalueRef<Self>, value: RvalueRef<u64>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
        let value = value.as_ptr() as *mut u64;
        std___cpp2rust_future_base::claim(LvalueRef::bind(&raw mut (*this).__base));
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
                LvalueRef::bind(&raw mut (*this).value_),
                Box::leak(Box::new(*value)) as *mut u64,
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std___cpp2rust_future_base::unclaim(LvalueRef::bind(&raw mut (*this).__base));
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub unsafe fn set_result_2_class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<
            std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
        >,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
        let f =  f.as_ptr() as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  ;
        {
            temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(__tmp_26 = std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ :: operator_call ( LvalueRef::bind(&raw mut ( * f ) ) , ) );
                std___cpp2rust_future_state_unsigned_long_::set_1_unsigned_long(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_26),
                )
            }
        };
    }
}
impl Destructible for std___cpp2rust_future_state_unsigned_long_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_future_state_unsigned_long_::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_set_result_56(
    state: LvalueRef<std___cpp2rust_future_state_unsigned_long_>,
    f: LvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_>,
) {
    let state = state.as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_;
    let f = f.as_ptr()
        as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        std___cpp2rust_future_state_unsigned_long_::set_result_2_class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ref ( LvalueRef::bind(&raw mut ( * state ) ) , LvalueRef ::bind ( f ) , ) ;
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            std___cpp2rust_future_base::set_exception(
                LvalueRef::bind(&raw mut (*state).__base),
                libcc2rs::current_exception(),
            );
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_void_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_future_void_ {
    pub unsafe fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_void_;
        std___cpp2rust_future_base::wait(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_future_void_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_void_))
                .__base,
        ));
    }
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_void__;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
    }
    unsafe fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_void_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_eq_28(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_void_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_void_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
}
impl Default for std___cpp2rust_future_void_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_void_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_void__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_unsigned_long_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__,
}
impl std___cpp2rust_future_unsigned_long_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(
        this: *mut Self,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let state =
            state.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_unsigned_long__;
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(state),
        );
    }
    unsafe fn state(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_unsigned_long_> {
        let this = this.as_ptr() as *const std___cpp2rust_future_unsigned_long_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ =
                &(*this).state_;
            operator_eq_29(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_unsigned_long_)),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_unsigned_long_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_unsigned_long_;
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_future_unsigned_long_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_unsigned_long_;
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
}
impl Default for std___cpp2rust_future_unsigned_long_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_unsigned_long_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>::default(),
            }
        }
    }
}
impl std_future_void_ {
    pub unsafe fn share(this: LvalueRef<Self>, __return: *mut std_shared_future_void_) {
        let this = this.as_ptr() as *mut std_future_void_;
        std_shared_future_void_::constructor_2(__return, RvalueRef::bind(&mut (*this)));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_void_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_promise_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_27(&raw mut (*this).state_);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_void_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_void_;
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
    pub unsafe fn get_future(this: LvalueRef<Self>, __return: *mut std_future_void_) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        std___cpp2rust_future_base::retrieve(LvalueRef::bind(
            &raw mut (*((std___cpp2rust_promise_void_::state(LvalueRef::bind(this))).as_ptr()
                as *mut std___cpp2rust_future_state_void_))
                .__base,
        ));
        {
            temporary!(__tmp_27: std_shared_ptr_std___cpp2rust_future_state_void__ = ZeroInitialization::zero_init());
            std_future_void_::constructor_2(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_27,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                        &raw mut __tmp_27,
                        LvalueRef::bind(&(*this).state_)
                    )
                )),
            )
        };
        return;
    }
    unsafe fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_eq_28(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            &mut (*((std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .as_ptr() as *mut std___cpp2rust_future_state_void_)),
        );
    }
    unsafe fn finish_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(LvalueRef::bind(
                &(*this).state_
            ))
        );
        __cpp2rust_at_thread_exit_41(lambda!(
            {
                #[copy_constructor(
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9
                )]
                #[move_constructor(
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11
                )]
                let state: std_shared_ptr_std___cpp2rust_future_state_void__ = {
                    let mut __v: std_shared_ptr_std___cpp2rust_future_state_void__ =
                        ZeroInitialization::zero_init();
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                        &raw mut __v,
                        LvalueRef::bind(&state),
                    );
                    __v
                };
            },
            || {
                std___cpp2rust_future_base::finish(LvalueRef::bind(
                    &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                        LvalueRef::bind(&raw const state),
                    ))
                    .__base,
                ));
            }
        ));
    }
}
impl Destructible for std___cpp2rust_promise_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_void_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_void__ = &(*this).state_;
            operator_ne_30(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__
{
    pub __base: std___cpp2rust_future_state_unsigned_long_,
    f_: std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(c"St25__cpp2rust_deferred_stateImSt21__cpp2rust_async_callImPFmmEJiEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_unsigned_long_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::is_deferred(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_future_base  , std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *const std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ), ) },complete: |__this, | unsafe { std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::complete(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_future_base  , std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ), ) },}; pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  , __base.__base) as *const std___cpp2rust_future_base  ), ) } pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  , __base.__base) as *mut std___cpp2rust_future_base  ), ) } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>) { let __p =  this.as_ptr() as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  ; std___cpp2rust_future_state_unsigned_long_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); std_atomic_bool_::constructor_2(&raw mut (*this).called_, false ) ;
} pub unsafe fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; return ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , std_memory_order_memory_order_seq_cst , ) ) ;
} pub unsafe fn complete ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; if ! ( std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(&raw const ( * this ) . called_ . __base ) , true , std_memory_order_memory_order_seq_cst , ) ) {   { let _state: *mut std___cpp2rust_future_state_unsigned_long_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  = & mut ( * this ) . f_ ; __cpp2rust_set_result_56 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} } }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__
{
    pub __base: std___cpp2rust_future_state_unsigned_long_,
    f_: std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
    thread_: std_thread,
}
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(c"St22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_future_state_unsigned_long_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base.__base) as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, | unsafe { std___cpp2rust_future_base::is_deferred(LvalueRef::bind( __this.as_ptr() as *const std___cpp2rust_future_base  ), ) },complete: |__this, | unsafe { std___cpp2rust_future_base::complete(LvalueRef::bind( __this.as_ptr() as *mut std___cpp2rust_future_base  ), ) },}; }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ ) { let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>) { let __p =  this.as_ptr() as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; let __p =  base_ptr!(__p, __base.__base) as *mut std___cpp2rust_future_base  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { pub unsafe fn constructor_1(this: *mut Self, f: RvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  ; std___cpp2rust_future_state_unsigned_long_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); (&raw mut (*this).thread_).write(<std_thread >::default() ); { temporary!(__tmp_29: MemberFunctionPointer< Option<unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > = ZeroInitialization::zero_init());temporary!(__tmp_30: *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ = ZeroInitialization::zero_init());temporary!(__tmp_28: std_thread = ZeroInitialization::zero_init());  { temporary!(__tmp_28, std_thread::constructor_2_3(&raw mut __tmp_28, RvalueRef::bind(temporary!(__tmp_29 = MemberFunctionPointer::new ( Some(std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::run as unsafe fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)) ) ) ), RvalueRef::bind(temporary!(__tmp_30 = this ) )) ); assign!(( * this ) . thread_  = RvalueRef(__tmp_28)) }   } ;
} unsafe fn run ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ;   { let _state: *mut std___cpp2rust_future_state_unsigned_long_  = & mut ( * this ) . __base ; let _f: *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  = & mut ( * this ) . f_ ; __cpp2rust_set_result_56 ( LvalueRef ::bind ( _state ) , LvalueRef ::bind ( _f ) , ) }   ;
std___cpp2rust_future_base::finish ( LvalueRef::bind(&raw mut ( * this ) . __base . __base ) , ) ;
} }
impl Destructible for std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  ; (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0)); std_thread::join ( LvalueRef::bind(&raw mut ( * this ) . thread_ ) , ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).thread_));
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
} unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: TrueType,
        f: Option<unsafe fn(u64) -> u64>,
        values: RvalueRef<i32>,
    ) {
        let values = values.as_ptr() as *mut i32;
        (&raw mut (*this).f_).write(f);
        std_tuple_int_::constructor_3_1(&raw mut (*this).args_, RvalueRef::bind(values));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    f_: Option<unsafe fn(u64) -> u64>,
    args_: std_tuple_int_,
}
impl std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this =  this.as_ptr() as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  ;
        return std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::call_3_0 ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0_ >::default() , ) ;
    }
    unsafe fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) -> u64 {
        let this =  this.as_ptr() as *mut std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_  ;
        return {
            let _f: *mut Option<unsafe fn(u64) -> u64> = &mut ((*this).f_);
            let _args: *mut i32 =
                (get_19(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut i32;
            __invoke_5(RvalueRef::bind(_f), RvalueRef::bind(_args))
        };
    }
}
pub unsafe fn async_57(
    __return: *mut std_future_unsigned_long_,
    mut policy: std_launch,
    f: Option<unsafe fn(u64) -> u64>,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    let mut state: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ =
        <std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>::default();
    let _dtor_state = DestroyGuard::new(&raw mut state);
    if ({
        let _a: std_launch = policy;
        operator_bitand_53(_a, std_launch_async)
    }) == (std_launch_async)
    {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || unsafe {
            object!(call, std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::constructor_1_1(TrueType , f , RvalueRef::bind(args )));
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::reset_25_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  = Box::leak(Box::new(<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >::zero_init())); std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
            {
                temporary!(__tmp_31: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
                std_future_unsigned_long_::constructor_2(
                    __return,
                    ParameterObject::bind(temporary!(
                        __tmp_31,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                            &raw mut __tmp_31,
                            RvalueRef::bind(&mut state)
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_system_error>("St12system_error") {
                    let error: *const std_system_error = __thrown;
                    if {
                        temporary!(__tmp_32: std_error_condition = ZeroInitialization::zero_init());
                        ({
                            let _a: *const std_error_code =
                                (std_system_error::code(LvalueRef::bind(&raw const (*error))))
                                    .as_ptr()
                                    as *const std_error_code;
                            temporary!(
                                __tmp_32,
                                std_error_condition::constructor_3_1(
                                    &raw mut __tmp_32,
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_32))
                        }) || (({
                            let _a: std_launch = policy;
                            operator_bitand_53(_a, std_launch_deferred)
                        }) != (std_launch_deferred))
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(call, std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::constructor_1_1(TrueType , f , RvalueRef::bind(args )));
    std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::reset_25_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void ( LvalueRef::bind(&raw mut state ) , { let __p: *mut std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  = Box::leak(Box::new(<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >::zero_init())); std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::constructor_1(__p, RvalueRef::bind(& mut call )) ;
__p } , ) ;
    {
        temporary!(__tmp_33: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ = ZeroInitialization::zero_init());
        std_future_unsigned_long_::constructor_2(
            __return,
            ParameterObject::bind(temporary!(
                __tmp_33,
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                    &raw mut __tmp_33,
                    RvalueRef::bind(&mut state)
                )
            )),
        )
    };
    return;
}
pub unsafe fn async_58(
    __return: *mut std_future_unsigned_long_,
    f: Option<unsafe fn(u64) -> u64>,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    async_57(
        __return,
        operator_bitor_54(std_launch_async, std_launch_deferred),
        f,
        RvalueRef::bind(args),
    );
    return;
}
static mut category_51: libcc2rs::LazyStatic<std___cpp2rust_future_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_future_category = {
                let mut __v: std___cpp2rust_future_category = ZeroInitialization::zero_init();
                std___cpp2rust_future_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_51,
                )))
            });
            __static
        }
    });
pub unsafe fn worker_59(mut i: usize) {
    if (i) == (7_usize) {
        libc::puts(c"seven".as_ptr());
    }
}
pub unsafe fn twice_60(mut i: usize) -> usize {
    return (2_usize).wrapping_mul(i);
}
pub unsafe fn wait_for_61(f: LvalueRef<std_future_void_>) {
    let f = f.as_ptr() as *mut std_future_void_;
    std___cpp2rust_future_void_::wait(LvalueRef::bind(&raw const (*f).__base));
}
pub unsafe fn cmp_62(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return ((*(a as *const usize)) < (*(b as *const usize))) as i32;
}
pub unsafe fn apply_63(mut f: Option<unsafe fn(u64) -> u64>, mut x: usize) -> usize {
    return (f).unwrap()(x as u64) as usize;
}
pub unsafe fn fwd_64(f: Option<unsafe fn(u64) -> u64>, mut x: usize) -> usize {
    return (f).unwrap()(x as u64) as usize;
}
pub unsafe fn deduced_65(mut f: Option<unsafe fn(u64) -> u64>, mut a: u64) -> u64 {
    return (f).unwrap()(a);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: Option<unsafe fn(u64) -> u64> = std::mem::transmute::<
        Option<unsafe fn(usize) -> usize>,
        Option<unsafe fn(u64) -> u64>,
    >(Some(twice_60 as unsafe fn(usize) -> usize));
    let mut q: Option<unsafe fn(usize) -> usize> =
        std::mem::transmute::<Option<unsafe fn(u64) -> u64>, Option<unsafe fn(usize) -> usize>>(p);
    q = Some(twice_60 as unsafe fn(usize) -> usize);
    p = std::mem::transmute::<Option<unsafe fn(usize) -> usize>, Option<unsafe fn(u64) -> u64>>(q);
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        (q).unwrap()(3_usize),
        (p).unwrap()(4_u64),
    );
    libc::printf(
        c"%zu %zu %zu\n".as_ptr() as *const libc::c_char,
        apply_63(
            std::mem::transmute::<Option<unsafe fn(usize) -> usize>, Option<unsafe fn(u64) -> u64>>(
                Some(twice_60 as unsafe fn(usize) -> usize),
            ),
            5_usize,
        ),
        fwd_64(
            std::mem::transmute::<Option<unsafe fn(usize) -> usize>, Option<unsafe fn(u64) -> u64>>(
                Some(twice_60 as unsafe fn(usize) -> usize),
            ),
            6_usize,
        ),
        deduced_65(
            std::mem::transmute::<Option<unsafe fn(usize) -> usize>, Option<unsafe fn(u64) -> u64>>(
                Some(twice_60 as unsafe fn(usize) -> usize),
            ),
            7_usize as u64,
        ),
    );
    object!(
        fn_,
        std_function_unsigned_long__unsigned_long__::constructor_5_1(std::mem::transmute::<
            Option<unsafe fn(usize) -> usize>,
            Option<unsafe fn(u64) -> u64>,
        >(Some(
            twice_60 as unsafe fn(usize) -> usize
        )))
    );
    libc::printf(
        c"%lu\n".as_ptr() as *const libc::c_char,
        std_function_unsigned_long__unsigned_long__::operator_call(
            LvalueRef::bind(&raw const fn_),
            8_u64,
        ),
    );
    object!(t, std_thread, |t| {
        temporary!(__tmp_34: u64 = ZeroInitialization::zero_init());
        std_thread::constructor_2_1(
            t,
            std::mem::transmute::<Option<unsafe fn(usize)>, Option<unsafe fn(u64)>>(Some(
                worker_59 as unsafe fn(usize),
            )),
            RvalueRef::bind(temporary!(__tmp_34 = 7_usize as u64)),
        )
    });
    std_thread::join(LvalueRef::bind(&raw mut t));
    object!(ts, CxxVector<std_thread>, |ts| Constructor::construct(
        ts,
        ()
    ));
    {
        temporary!(__tmp_36: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std_thread = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut ts).bind_lvalue(),
            (temporary!(
                __tmp_35,
                std_thread::constructor_2_1(
                    &raw mut __tmp_35,
                    std::mem::transmute::<Option<unsafe fn(usize)>, Option<unsafe fn(u64)>>(Some(
                        worker_59 as unsafe fn(usize)
                    )),
                    RvalueRef::bind(temporary!(__tmp_36 = 7_u64))
                )
            ))
            .bind_rvalue(),
        )
    };
    std_thread::join(LvalueRef::bind(&raw mut (*(ts).back())));
    object!(pr, std_promise_void_::constructor_1());
    object!(f, std_future_void_, |f| {
        std___cpp2rust_promise_void_::get_future(LvalueRef::bind(&raw mut pr.__base), f)
    });
    object!(w, std_thread, |w| {
        temporary!(__tmp_37: *mut std_future_void_ = ZeroInitialization::zero_init());
        std_thread::constructor_2_2(
            w,
            Some(wait_for_61 as unsafe fn(LvalueRef<std_future_void_>)),
            RvalueRef::bind(temporary!(__tmp_37 = ref_66(LvalueRef::bind(&mut f),))),
        )
    });
    std_promise_void_::set_value(LvalueRef::bind(&raw mut pr));
    std_thread::join(LvalueRef::bind(&raw mut w));
    let mut b : std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ = bind_26 ( std::mem::transmute::<Option<unsafe fn(usize ,) -> usize > , Option<unsafe fn(u64 ,) -> u64 > >(Some(twice_60 as unsafe fn(usize ,) -> usize ) ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_24)) ) , ) ;
    {
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_38 = 9);
            std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_38 ) , )
        })
    };
    object!(v, CxxVector<u64>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1_u64, 2_u64, 3_u64,]) as *const u64, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_39: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<u64> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_39 = (v).begin());
                temporary!(__tmp_40 = (v).end());
                temporary!(__tmp_41 = (v).begin());
                transform_67(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_39),
                    ParameterObject::bind(&mut __tmp_40),
                    ParameterObject::bind(&mut __tmp_41),
                    std::mem::transmute::<
                        Option<unsafe fn(usize) -> usize>,
                        Option<unsafe fn(u64) -> u64>,
                    >(Some(twice_60 as unsafe fn(usize) -> usize)),
                )
            };
        }
    };
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        *(v).element(2_usize),
    );
    {
        temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_future_unsigned_long_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            std_future_unsigned_long_::get(LvalueRef::bind(
                &mut (*(temporary!(__tmp_42, {
                    temporary!(__tmp_43 = 11);
                    async_58(
                        &raw mut __tmp_42,
                        std::mem::transmute::<
                            Option<unsafe fn(usize) -> usize>,
                            Option<unsafe fn(u64) -> u64>,
                        >(Some(twice_60 as unsafe fn(usize) -> usize)),
                        RvalueRef::bind(&mut __tmp_43),
                    )
                }))),
            )),
        )
    };
    0
}
pub unsafe fn transform_67(
    __return: *mut RandomAccessIterator<u64>,
    first: ParameterObject<RandomAccessIterator<u64>>,
    last: ParameterObject<RandomAccessIterator<u64>>,
    out: ParameterObject<RandomAccessIterator<u64>>,
    mut op: Option<unsafe fn(u64) -> u64>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<u64>;
    let last = last.as_ptr() as *mut RandomAccessIterator<u64>;
    let out = out.as_ptr() as *mut RandomAccessIterator<u64>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut u64)) = (op)
                .unwrap()(
                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut u64),
            );
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn make_exception_ptr_55(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut std_future_error;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_future_error =
                    Box::leak(Box::new(<std_future_error>::zero_init()));
                std_future_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn type_info_of_7(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_68 = *libcc2rs::LazyStatic::get(&raw mut first_69);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_69)) = {
        let __p: *mut Node_68 = Box::leak(Box::new(<Node_68>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*libcc2rs::LazyStatic::get(&raw mut first_69));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_69))).info);
}
pub unsafe fn ref_66(object: LvalueRef<std_future_void_>) -> *mut std_future_void_ {
    let object = object.as_ptr() as *mut std_future_void_;
    return (object).bind_lvalue().as_ptr();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_68 {
    pub info: std_type_info,
    pub next: *mut Node_68,
}
static mut first_69: libcc2rs::LazyStatic<*mut Node_68> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn allocator_allocate_70(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u64>;
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_71(
    self_: LvalueRef<CxxAllocator<std_thread>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_thread {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_thread>;
    return <CxxAllocator<std_thread> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_72(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_73(_a0: LvalueRef<Const<CxxAllocator<std_thread>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_thread>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_thread>() as u64) as usize;
}
pub unsafe fn allocator_construct_74(
    _a0: LvalueRef<CxxAllocator<std_thread>>,
    mut object: *mut std_thread,
    args: RvalueRef<std_thread>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_thread>;
    let args = args.as_ptr() as *mut std_thread;
    {
        let __p: *mut std_thread = (object as *mut ::libc::c_void).cast();
        std_thread::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_75(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *const u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_76(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *mut u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_77(_a0: LvalueRef<CxxAllocator<u64>>, mut object: *mut u64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
}
pub unsafe fn allocator_destroy_78(
    _a0: LvalueRef<CxxAllocator<std_thread>>,
    mut object: *mut std_thread,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_thread>;
    <std_thread as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_void__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_unsigned_long__ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_function_unsigned_long__unsigned_long__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__unsigned_long__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_unsigned_long__unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__unsigned_long__::move_assign is never defined")
    }
}
impl MoveAssignable for std_future_unsigned_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_unsigned_long_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut _1_24);
}
