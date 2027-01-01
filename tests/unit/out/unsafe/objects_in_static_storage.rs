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
pub struct Env {
    pub __vptr: VPtr<Env_VTable>,
    pub value: i32,
    pub self_: *mut i32,
}
pub struct Env_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Env, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Env),
    pub __destroy: unsafe fn(*mut Env),
    pub get: unsafe fn(LvalueRef<Env>) -> i32,
}
impl Env {
    const __VTABLE_0: Env_VTable = Env_VTable {
        __type: TypeInfo::of::<Env>(c"3Env"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Env>() {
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
        get: |__this| unsafe { Env::get(LvalueRef::bind((__this.as_ptr() as *mut Env))) },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Env>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Env)).__vptr.get().get;
        __f(this)
    }
}
impl Env {
    unsafe fn delete_virtual(__p: *mut Env) {
        let __p = (__p as *mut Env);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Env {
    unsafe fn destroy_virtual(this: LvalueRef<Env>) {
        let __p = (this.as_ptr() as *mut Env);
        let __p = (__p as *mut Env);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Env {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Env::__VTABLE_0));
        (&raw mut (*this).value).write(7);
        (&raw mut (*this).self_).write((&mut (*this).value as *mut i32));
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Env);
        return (*(*this).self_);
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut Env);
        (*this).value = v;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Env>>) {
        let _a0 = (_a0.as_ptr() as *const Env);
        (&raw mut (*this).__vptr).write(VPtr::new(&Env::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
        (&raw mut (*this).self_).write((*_a0).self_);
    }
}
impl Destructible for Env {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Env);
        (&raw mut (*this).__vptr).write(VPtr::new(&Env::__VTABLE_0));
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
pub struct Derived {
    pub __base: Env,
}
impl Derived {
    const __VTABLE_0: Env_VTable = Env_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Env>() {
                return (base_ptr!(__p, __base) as *mut Env).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Derived, __base) as *mut Derived);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Derived::get(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut Env), Derived, __base) as *mut Derived),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Derived>) -> i32 {
        Env::get_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Derived), __base) as *mut Env),
        ))
    }
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = (base_ptr!(__p, __base) as *mut Env);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = (this.as_ptr() as *mut Derived);
        let __p = (base_ptr!(__p, __base) as *mut Env);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Derived);
        return ((Env::get(LvalueRef::bind(&raw mut (*this).__base))) * (10));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = (_a0.as_ptr() as *const Derived);
        Env::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = (_a0.as_ptr() as *mut Derived);
        Env::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Env::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Single_Derived_ {
    storage_: std_aligned_storage_24__8__type,
}
impl Single_Derived_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).storage_).write(<std_aligned_storage_24__8__type>::default());
        {
            let __p: *mut Derived =
                ((&mut (*this).storage_ as *mut std_aligned_storage_24__8__type)
                    as *mut ::libc::c_void)
                    .cast();
            Derived::constructor_1(__p);
            __p
        };
    }
    pub unsafe fn env(this: LvalueRef<Self>) -> *mut Env {
        let this = (this.as_ptr() as *mut Single_Derived_);
        return ((&mut (*this).storage_ as *mut std_aligned_storage_24__8__type) as *mut Env);
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Bytes_Derived_ {
    storage_: [u8; 24],
}
impl Bytes_Derived_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).storage_).write([0_u8; 24]);
        {
            let __p: *mut Derived = ((*this).storage_.as_mut_ptr() as *mut ::libc::c_void).cast();
            Derived::constructor_1(__p);
            __p
        };
    }
    pub unsafe fn env(this: LvalueRef<Self>) -> *mut Derived {
        let this = (this.as_ptr() as *mut Bytes_Derived_);
        return ((*this).storage_.as_mut_ptr() as *mut Derived);
    }
}
pub unsafe fn first_1() -> *mut Env {
    std::cell::LazyCell::force(&*&raw const s_2);
    return Single_Derived_::env(LvalueRef::bind(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut s_2)),
    ));
}
static mut s_2: std::cell::LazyCell<Box<Single_Derived_>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Single_Derived_> = Box::new(ZeroInitialization::zero_init());
        Single_Derived_::constructor_1(&raw mut *__v);
        __v
    }
});
pub unsafe fn second_3() -> *mut Env {
    std::cell::LazyCell::force(&*&raw const s_4);
    return (base_ptr!(
        Bytes_Derived_::env(LvalueRef::bind(
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut s_4))
        ),),
        __base
    ) as *mut Env);
}
static mut s_4: std::cell::LazyCell<Box<Bytes_Derived_>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Bytes_Derived_> = Box::new(ZeroInitialization::zero_init());
        Bytes_Derived_::constructor_1(&raw mut *__v);
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Compare_ {
    pub __vptr: VPtr<Compare__VTable>,
}
pub struct Compare__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Compare_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Compare_),
    pub __destroy: unsafe fn(*mut Compare_),
    pub compare: unsafe fn(LvalueRef<Const<Compare_>>, i32, i32) -> i32,
    pub base: unsafe fn(LvalueRef<Const<Compare_>>) -> i32,
}
impl Compare_ {
    const __VTABLE_0: Compare__VTable = Compare__VTable {
        __type: TypeInfo::of::<Compare_>(c"7Compare"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Compare_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        compare: |__this, __a0, __a1| pure_virtual_call(),
        base: |__this| unsafe {
            Compare_::base(LvalueRef::bind((__this.as_ptr() as *const Compare_)))
        },
    };
    pub unsafe fn compare_virtual(this: LvalueRef<Const<Compare_>>, __a0: i32, __a1: i32) -> i32 {
        let __f = (*(this.as_ptr() as *const Compare_)).__vptr.get().compare;
        __f(this, __a0, __a1)
    }
    pub unsafe fn base_virtual(this: LvalueRef<Const<Compare_>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Compare_)).__vptr.get().base;
        __f(this)
    }
}
impl Compare_ {
    unsafe fn delete_virtual(__p: *mut Compare_) {
        let __p = (__p as *mut Compare_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Compare_ {
    unsafe fn destroy_virtual(this: LvalueRef<Compare_>) {
        let __p = (this.as_ptr() as *mut Compare_);
        let __p = (__p as *mut Compare_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Compare_ {
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Compare_);
        return 1;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Compare_>>) {
        let _a0 = (_a0.as_ptr() as *const Compare_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Compare_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Compare_::__VTABLE_0));
    }
}
impl Destructible for Compare_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Compare_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Compare_::__VTABLE_0));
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
pub struct Less {
    pub __base: Compare_,
}
impl Less {
    const __VTABLE_0: Compare__VTable = Compare__VTable {
        __type: TypeInfo::of::<Less>(c"4Less"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Less, __base) as *mut Less);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Less>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Compare_>() {
                return (base_ptr!(__p, __base) as *mut Compare_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Less, __base) as *mut Less);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Less, __base) as *mut Less);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        compare: |__this, __a0, __a1| unsafe {
            Less::compare(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const Compare_), Less, __base)
                        as *const Less),
                ),
                __a0,
                __a1,
            )
        },
        base: |__this| unsafe {
            Compare_::base(LvalueRef::bind((__this.as_ptr() as *const Compare_)))
        },
    };
    pub unsafe fn compare_virtual(this: LvalueRef<Const<Less>>, __a0: i32, __a1: i32) -> i32 {
        Compare_::compare_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *const Less), __base) as *const Compare_)),
            __a0,
            __a1,
        )
    }
}
impl Less {
    unsafe fn delete_virtual(__p: *mut Less) {
        let __p = (base_ptr!(__p, __base) as *mut Compare_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Less {
    unsafe fn destroy_virtual(this: LvalueRef<Less>) {
        let __p = (this.as_ptr() as *mut Less);
        let __p = (base_ptr!(__p, __base) as *mut Compare_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Less {
    pub unsafe fn compare(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = (this.as_ptr() as *const Less);
        return (((a) < (b)) as i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Less>>) {
        let _a0 = (_a0.as_ptr() as *const Less);
        Compare_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Less>) {
        let _a0 = (_a0.as_ptr() as *mut Less);
        Compare_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Compare_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Less::__VTABLE_0));
    }
}
impl Forever_Less_ {
    pub unsafe fn constructor_1_1(this: *mut Self) {
        (&raw mut (*this).storage_).write(<std_aligned_storage_8__8__type>::default());
        {
            let __p: *mut Less = ((&mut (*this).storage_ as *mut std_aligned_storage_8__8__type)
                as *mut ::libc::c_void)
                .cast();
            Less::constructor_1(__p);
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Forever_Less_ {
    storage_: std_aligned_storage_8__8__type,
}
impl Forever_Less_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> *mut Less {
        let this = (this.as_ptr() as *mut Forever_Less_);
        return ((&mut (*this).storage_ as *mut std_aligned_storage_8__8__type) as *mut Less);
    }
}
pub unsafe fn less_6() -> *const Compare_ {
    std::cell::LazyCell::force(&*&raw const s_7);
    return (base_ptr!(
        Forever_Less_::get(LvalueRef::bind(
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut s_7))
        ),),
        __base
    ) as *const Compare_);
}
static mut s_7: std::cell::LazyCell<Box<Forever_Less_>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Forever_Less_> = Box::new(ZeroInitialization::zero_init());
        Forever_Less_::constructor_1_1(&raw mut *__v);
        __v
    }
});
pub static mut global_8: std::cell::LazyCell<Box<Bytes_Derived_>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: Box<Bytes_Derived_> = Box::new(ZeroInitialization::zero_init());
            Bytes_Derived_::constructor_1(&raw mut *__v);
            __v
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (Compare_::compare_virtual(LvalueRef::bind(&raw const (*less_6())), 1, 2)),
        (Compare_::base_virtual(LvalueRef::bind(&raw const (*less_6())))),
    );
    Env::set(LvalueRef::bind(&raw mut (*first_1())), 3);
    Env::set(LvalueRef::bind(&raw mut (*second_3())), 4);
    Env::set(
        LvalueRef::bind(
            &raw mut (*Bytes_Derived_::env(LvalueRef::bind(
                &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_8)),
            )))
            .__base,
        ),
        5,
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (Env::get_virtual(LvalueRef::bind(&raw mut (*first_1())))),
        (Env::get_virtual(LvalueRef::bind(&raw mut (*second_3())))),
        (Derived::get_virtual(LvalueRef::bind(
            &raw mut (*Bytes_Derived_::env(LvalueRef::bind(
                &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_8)),
            ))),
        ))),
    );
    object!(local, Bytes_Derived_::constructor_1());
    Env::set(
        LvalueRef::bind(&raw mut (*Bytes_Derived_::env(LvalueRef::bind(&raw mut local))).__base),
        6,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Derived::get_virtual(LvalueRef::bind(
            &raw mut (*Bytes_Derived_::env(LvalueRef::bind(&raw mut local))),
        ))),
    );
    0
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_aligned_storage_24__8__type {
    pub __data: [u8; 24],
    pub __align: anon_0,
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_5 {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_aligned_storage_8__8__type {
    pub __data: [u8; 8],
    pub __align: anon_5,
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_8);
}
