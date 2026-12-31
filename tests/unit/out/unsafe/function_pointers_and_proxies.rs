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
impl std_function_int__Base_ref__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: Option<unsafe fn(LvalueRef<Base>, i32) -> i32>,
    ) {
        (&raw mut (*this).callable_)
            .write(std_function_int__Base_ref__int__::make_17_int__ref__struct_Base_ref__int_(f));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__Base_ref__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
}
impl std_function_int__Base_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Base>,
        mut args_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__Base_ref__int__);
        let args_0 = (args_0.as_ptr() as *mut Base);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args_0),
            args_1,
        );
    }
    unsafe fn make_17_int__ref__struct_Base_ref__int_(
        f: Option<unsafe fn(LvalueRef<Base>, i32) -> i32>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ >::zero_init()));
                {
                    temporary!(__tmp_0: Option<unsafe fn(LvalueRef<Base >,i32 ,) -> i32 > = ZeroInitialization::zero_init());
                    std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::constructor_2(__p, RvalueRef::bind(temporary!(__tmp_0 = f ) ))
                };
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
    }
}
impl Destructible for std_function_int__Base_ref__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__Base_ref__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__Base_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__Base_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__Base_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__Base_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__Base_ref__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__Base_ref__int_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        LvalueRef<Base>,
        i32,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__Base_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJR4BaseiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__Base_ref__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__Base_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    pub __base: std___cpp2rust_callable_base_int__Base_ref__int_,
    f_: Option<unsafe fn(LvalueRef<Base>, i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
            >(c"St19__cpp2rust_callableIPFiR4BaseiEiJS1_iEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_callable_base_int__Base_ref__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| unsafe {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base) as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ )), __a0,__a1,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base) as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ )), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__Base_ref__int_ ), std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base) as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ )), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ ), __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_ )), __a0,__a1,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        std___cpp2rust_callable_base_int__Base_ref__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ ), __base) as *const std___cpp2rust_callable_base_int__Base_ref__int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Base_ref__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ ), __base) as *const std___cpp2rust_callable_base_int__Base_ref__int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int__Base_ref__int_>
    for std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_)
    }
}
impl Downcast<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>
    for std___cpp2rust_callable_base_int__Base_ref__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int__Base_ref__int_,
    ) -> *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
            __base
        ) as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_)
    }
}
impl Polymorphic for std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = (f.as_ptr() as *const Option<unsafe fn(LvalueRef<Base>, i32) -> i32>);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>,
    ) {
        let f = (f.as_ptr() as *mut Option<unsafe fn(LvalueRef<Base>, i32) -> i32>);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f));
    }
    pub unsafe fn call(this: LvalueRef<Self>, args_0: LvalueRef<Base>, mut args_1: i32) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        let args_0 = (args_0.as_ptr() as *mut Base);
        {
            return ((*this).f_).unwrap()(LvalueRef::bind(args_0), args_1);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__Base_ref__int_ {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_  = Box::leak(Box::new(<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ >::zero_init()));
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::constructor_1(__p, LvalueRef::bind(& ( ( * this ) . f_ ) )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Base_ref__int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr()
            as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        return LvalueRef::bind(
            ((type_info_of_0(c"PFiR4BaseiE".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(((*_a0).f_));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_);
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(((*_a0).f_));
    }
}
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub f: unsafe fn(LvalueRef<Base>, i32) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        f: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn f_virtual(this: LvalueRef<Base>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Base)).__vptr.get().f;
        __f(this, __a0)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct D1 {
    pub __base: Base,
}
impl D1 {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<D1>(c"2D1"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D1, __base) as *mut D1);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D1>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, D1, __base) as *mut D1);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D1, __base) as *mut D1);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| unsafe {
            D1::f(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Base), D1, __base) as *mut D1),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<D1>, __a0: i32) -> i32 {
        Base::f_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut D1), __base) as *mut Base)),
            __a0,
        )
    }
}
impl Upcast<Base> for D1 {
    unsafe fn upcast(__p: *mut D1) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<D1> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut D1 {
        (derived_ptr!(__p, D1, __base) as *mut D1)
    }
}
impl Polymorphic for D1 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D1) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D1 {
    unsafe fn delete_virtual(__p: *mut D1) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D1 {
    unsafe fn destroy_virtual(this: LvalueRef<D1>) {
        let __p = (this.as_ptr() as *mut D1);
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D1 {
    pub unsafe fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut D1);
        return ((x) + (1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D1>>) {
        let _a0 = (_a0.as_ptr() as *const D1);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D1>) {
        let _a0 = (_a0.as_ptr() as *mut D1);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct D2 {
    pub __base: Base,
    pub k: i32,
}
impl D2 {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<D2>(c"2D2"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D2, __base) as *mut D2);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, D2, __base) as *mut D2);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D2, __base) as *mut D2);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| unsafe {
            D2::f(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Base), D2, __base) as *mut D2),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<D2>, __a0: i32) -> i32 {
        Base::f_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut D2), __base) as *mut Base)),
            __a0,
        )
    }
}
impl Upcast<Base> for D2 {
    unsafe fn upcast(__p: *mut D2) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<D2> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut D2 {
        (derived_ptr!(__p, D2, __base) as *mut D2)
    }
}
impl Polymorphic for D2 {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D2) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D2 {
    unsafe fn delete_virtual(__p: *mut D2) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D2 {
    unsafe fn destroy_virtual(this: LvalueRef<D2>) {
        let __p = (this.as_ptr() as *mut D2);
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D2 {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D2::__VTABLE_0));
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut D2);
        return ((x) * ((*this).k));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<D2>>) {
        let _a0 = (_a0.as_ptr() as *const D2);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D2::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<D2>) {
        let _a0 = (_a0.as_ptr() as *mut D2);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D2::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
}
pub unsafe fn apply_1(b: LvalueRef<Base>, mut x: i32) -> i32 {
    let b = (b.as_ptr() as *mut Base);
    return Base::f_virtual(LvalueRef::bind(&raw mut (*b)), x);
}
pub unsafe fn viaD_2(d: LvalueRef<D1>, mut x: i32) -> i32 {
    let d = (d.as_ptr() as *mut D1);
    return ((D1::f_virtual(LvalueRef::bind(&raw mut (*d)), x)) + (100));
}
pub unsafe fn cb_3(s: LvalueRef<Const<Vec<libc::c_char>>>) -> i32 {
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    return (((*s).len() - 1) as i32);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Reg {
    __empty: u8,
}
impl Reg {
    pub unsafe fn all() -> LvalueRef<CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>> {
        libcc2rs::LazyStatic::get(&raw mut v_4);
        return LvalueRef::bind(&mut (*libcc2rs::LazyStatic::get(&raw mut v_4)));
    }
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut f: Option<unsafe fn(LvalueRef<Base>, i32) -> i32>,
    ) {
        (&raw mut (*this).__empty).write(0);
        CxxVector::push_back(
            ((Reg::all()).as_ptr()
                as *mut CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>)
                .bind_lvalue(),
            (f),
        );
    }
}
static mut v_4: libcc2rs::LazyStatic<CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> = {
                let mut __v: CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> =
                    ZeroInitialization::zero_init();
                Constructor::construct((&raw mut __v), ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut v_4,
                )))
            });
            __static
        }
    });
pub static mut r1_5: libcc2rs::LazyStatic<Reg> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Reg = ZeroInitialization::zero_init();
        Reg::constructor_1(
            &raw mut __v,
            Some(apply_1 as unsafe fn(LvalueRef<Base>, i32) -> i32),
        );
        __v
    }
});
pub static mut r2_6: libcc2rs::LazyStatic<Reg> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Reg = ZeroInitialization::zero_init();
        Reg::constructor_1(
            &raw mut __v,
            Some(|b: LvalueRef<Base>, mut x: i32| -> i32 {
                unsafe {
                    let b = (b.as_ptr() as *mut Base);
                    return ((Base::f_virtual(LvalueRef::bind(&raw mut (*b)), x)) - (1));
                }
            }),
        );
        __v
    }
});
pub unsafe fn ref_out_7(a: LvalueRef<i32>, b: LvalueRef<Const<i32>>) {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *const i32);
    (*a) += (*b);
}
pub unsafe fn pick_8(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    return LvalueRef::bind(if ((*a) > (*b)) { (a) } else { (b) });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W {
    pub v: i32,
}
pub static mut swaps_9: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub unsafe fn swap_10(a: LvalueRef<W>, b: LvalueRef<W>) {
    let a = (a.as_ptr() as *mut W);
    let b = (b.as_ptr() as *mut W);
    (*libcc2rs::LazyStatic::get(&raw mut swaps_9)).prefix_inc();
    let mut t: i32 = (*a).v;
    (*a).v = (*b).v;
    (*b).v = t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(ws, (CxxVector<W>), |ws| Constructor::construct(
        (ws),
        ((&mut (CxxInitializerList::new(
            (&mut ([W { v: 1 }, W { v: 2 }, W { v: 3 },]) as *const W),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<W> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<W> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_1 = (ws).begin());
            temporary!(__tmp_2 = (ws).end());
            reverse_11(
                ParameterObject::bind(&mut __tmp_1),
                ParameterObject::bind(&mut __tmp_2),
            )
        })
    };
    {
        temporary!(__tmp_3: RandomAccessIterator<W> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<W> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = (ws).begin());
            temporary!(
                __tmp_4,
                Addition::addition(
                    (&raw mut __tmp_4),
                    (&mut ((ws).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            iter_swap_12(
                ParameterObject::bind(&mut __tmp_3),
                ParameterObject::bind(&mut __tmp_4),
            )
        })
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((*(ws).element((0_usize))).v),
        ((*(ws).element((2_usize))).v),
        (*libcc2rs::LazyStatic::get(&raw mut swaps_9)),
    );
    object!(d, D2::constructor_1(3));
    {
        let __range1: *mut CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> = ((Reg::all())
            .as_ptr()
            as *mut CxxVector<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>>);
        let mut __begin1: RandomAccessIterator<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> =
            (*__range1).begin();
        let mut __end1: RandomAccessIterator<Option<unsafe fn(LvalueRef<Base>, i32) -> i32>> =
            (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut f: Option<unsafe fn(LvalueRef<Base>, i32) -> i32> =
                (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Option<unsafe fn(LvalueRef<Base>, i32) -> i32>));
            libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                ((f).unwrap()(LvalueRef::bind(&mut d.__base), 5)),
            );
        }
    }
    let mut g: Option<unsafe fn(LvalueRef<Base>, i32) -> i32> =
        std::mem::transmute::<
            Option<unsafe fn(LvalueRef<D1>, i32) -> i32>,
            Option<unsafe fn(LvalueRef<Base>, i32) -> i32>,
        >(Some(viaD_2 as unsafe fn(LvalueRef<D1>, i32) -> i32));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((!((g).is_none())) as i32),
    );
    let mut v: Option<unsafe fn(LvalueRef<i32>, LvalueRef<Const<i32>>)> =
        Some(ref_out_7 as unsafe fn(LvalueRef<i32>, LvalueRef<Const<i32>>));
    let mut a: i32 = 1;
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5 = 2);
            (v).unwrap()(LvalueRef::bind(&mut a), LvalueRef::bind(&mut __tmp_5))
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (a));
    let mut b: i32 = 9;
    let mut pk: Option<unsafe fn(LvalueRef<i32>, LvalueRef<i32>) -> LvalueRef<i32>> =
        Some(pick_8 as unsafe fn(LvalueRef<i32>, LvalueRef<i32>) -> LvalueRef<i32>);
    (*(((pk).unwrap()(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b))).as_ptr() as *mut i32)) = 0;
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (a), (b));
    let mut cc: Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32> =
        Some(cb_3 as unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32);
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
                        (c"abcd".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"abcd".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                );
                (cc).unwrap()(LvalueRef::bind(&mut __tmp_6))
            }),
        )
    };
    object!(
        ff,
        std_function_int__Base_ref__int__::constructor_5_1(Some(
            apply_1 as unsafe fn(LvalueRef<Base>, i32) -> i32
        ))
    );
    object!(d1, D1::constructor_1());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_function_int__Base_ref__int__::operator_call(
            LvalueRef::bind(&raw const ff),
            LvalueRef::bind(&mut d1.__base),
            1,
        )),
    );
    let mut vp: *mut ::libc::c_void =
        std::mem::transmute::<
            Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32>,
            *mut ::libc::c_void,
        >((Some(cb_3 as unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32)));
    let mut back: Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32> =
        std::mem::transmute::<
            *mut ::libc::c_void,
            Option<unsafe fn(LvalueRef<Const<Vec<libc::c_char>>>) -> i32>,
        >(vp);
    {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
                        (c"xy".as_ptr()),
                        (0..).take_while(|&i| *(c"xy".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                (back).unwrap()(LvalueRef::bind(&mut __tmp_7))
            }),
        )
    };
    object!(vb, (CxxVector<bool>), |vb| Constructor::construct(
        (vb),
        (
            (&mut (CxxInitializerList::new((&mut ([true, false, true,]) as *const bool), 3)))
                .bind_parameter_object(),
        )
    ));
    let mut rf: *mut bool = (vb).element((1_usize));
    {
        *(rf) = (true);
        (rf)
    };
    let mut r2: *mut bool = (vb).element((0_usize));
    *(r2) = !*(r2);
    let mut t: bool = *((vb).element((2_usize)));
    {
        temporary!(__tmp_9: *mut bool = ZeroInitialization::zero_init());
        temporary!(__tmp_11: *mut bool = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_9 = (vb).element((2_usize))) as *mut *mut bool),
            (temporary!(__tmp_11 = (vb).element((0_usize))) as *const *mut bool),
        ) {
            (__tmp_8, __tmp_10) => {
                *(*__tmp_8) = *(*__tmp_10);
                (*__tmp_8)
            }
        }
    };
    {
        temporary!(__tmp_12: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_12 = (vb).begin());
            temporary!(
                __tmp_13,
                Addition::addition(
                    (&raw mut __tmp_13),
                    (&mut ((vb).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            iter_swap_13(
                ParameterObject::bind(&mut __tmp_12),
                ParameterObject::bind(&mut __tmp_13),
            )
        })
    };
    {
        let mut __begin1: RandomAccessIterator<bool> = (vb).begin();
        let mut __end1: RandomAccessIterator<bool> = (vb).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut q: bool =
                *(Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            libc::printf(c"%d".as_ptr() as *const libc::c_char, (q as i32));
        }
    }
    libc::printf(c" %d\n".as_ptr() as *const libc::c_char, (t as i32));
    {
        let mut __begin1: RandomAccessIterator<bool> = (vb).begin();
        let mut __end1: RandomAccessIterator<bool> = (vb).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            temporary!(__tmp_14: *mut bool = ZeroInitialization::zero_init());
            let e: *mut *mut bool = temporary!(
                __tmp_14 = Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr()
            );
            {
                *(*e) = (!(*(*e)));
                (*e)
            };
        }
    }
    {
        let mut __begin1: RandomAccessIterator<bool> = (vb).begin();
        let mut __end1: RandomAccessIterator<bool> = (vb).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut e: *mut bool =
                Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr();
            libc::printf(c"%d".as_ptr() as *const libc::c_char, ((*(e)) as i32));
        }
    }
    libc::puts((c"".as_ptr()));
    return 0;
}
pub unsafe fn iter_swap_12(
    a: ParameterObject<RandomAccessIterator<W>>,
    b: ParameterObject<RandomAccessIterator<W>>,
) {
    let a = (a.as_ptr() as *mut RandomAccessIterator<W>);
    let b = (b.as_ptr() as *mut RandomAccessIterator<W>);
    ({
        let _a: *mut W =
            &mut (*((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut W));
        let _b: *mut W =
            &mut (*((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut W));
        swap_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn iter_swap_13(
    a: ParameterObject<RandomAccessIterator<bool>>,
    b: ParameterObject<RandomAccessIterator<bool>>,
) {
    let a = (a.as_ptr() as *mut RandomAccessIterator<bool>);
    let b = (b.as_ptr() as *mut RandomAccessIterator<bool>);
    ::std::ptr::swap(
        (Indirection::indirection((a).bind_lvalue_const()).as_ptr()),
        (Indirection::indirection((b).bind_lvalue_const()).as_ptr()),
    );
}
pub unsafe fn reverse_11(
    first: ParameterObject<RandomAccessIterator<W>>,
    last: ParameterObject<RandomAccessIterator<W>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<W>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<W>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_15: RandomAccessIterator<W> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: RandomAccessIterator<W> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_15,
                    Constructor::construct((&raw mut __tmp_15), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_16,
                    Constructor::construct((&raw mut __tmp_16), ((last).bind_lvalue_const(),))
                );
                iter_swap_12(
                    ParameterObject::bind(&mut __tmp_15),
                    ParameterObject::bind(&mut __tmp_16),
                )
            })
        };
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_14 = (*libcc2rs::LazyStatic::get(&raw mut first_15));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_15)) = {
        let __p: *mut Node_14 = Box::leak(Box::new(<Node_14>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_15)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_15))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_14 {
    pub info: std_type_info,
    pub next: *mut Node_14,
}
static mut first_15: libcc2rs::LazyStatic<*mut Node_14> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<(LvalueRef<Const<Self>>,)> for W {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for W {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_function_int__Base_ref__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__Base_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut r1_5);
    libcc2rs::LazyStatic::get(&raw mut r2_6);
    libcc2rs::LazyStatic::get(&raw mut swaps_9);
}
