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
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_int__ref__int_(f));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    pub unsafe fn operator_assign_10_struct_Tag_0(
        this: LvalueRef<Self>,
        f: RvalueRef<Tag_>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = this.as_ptr() as *mut std_function_int__int__;
        let f = f.as_ptr() as *mut Tag_;
        let mut callable: *mut std___cpp2rust_callable_base_int__int_ =
            std_function_int__int__::make_17_struct_Tag(RvalueRef::bind(f));
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn target_15_int__ptr__int_(
        this: LvalueRef<Self>,
    ) -> *mut Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            {
                let mut found: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = {
                    let __p = (*this).callable_;
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                        let __f = (*__p).__vptr.get().__cast;
                        __f(
                            __p,
                            ::std::any::TypeId::of::<
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                            >(),
                        )
                            as *mut std___cpp2rust_callable_int__ptr__int___int__int_
                    }
                };
                if !(found).is_null() {
                    return std___cpp2rust_callable_int__ptr__int___int__int_::object(
                        LvalueRef::bind(&raw mut (*found)),
                    );
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn target_15_struct_Tag(this: LvalueRef<Self>) -> *mut Tag_ {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            {
                let mut found: *mut std___cpp2rust_callable_Tag__int__int_ = {
                    let __p = (*this).callable_;
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                        let __f = (*__p).__vptr.get().__cast;
                        __f(
                            __p,
                            ::std::any::TypeId::of::<std___cpp2rust_callable_Tag__int__int_>(),
                        ) as *mut std___cpp2rust_callable_Tag__int__int_
                    }
                };
                if !(found).is_null() {
                    return std___cpp2rust_callable_Tag__int__int_::object(LvalueRef::bind(
                        &raw mut (*found),
                    ));
                }
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn target_16_struct_Tag(this: LvalueRef<Const<Self>>) -> *const Tag_ {
        let this = this.as_ptr() as *const std_function_int__int__;
        return (std_function_int__int__::target_15_struct_Tag(LvalueRef::bind(
            &raw mut (*(this).cast_mut()),
        )))
        .cast_const();
    }
    unsafe fn make_17_int__ref__int_(
        f: Option<unsafe fn(i32) -> i32>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        {}
        return {
            temporary!(__tmp_0: Option<unsafe fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
            base_ptr!(
                {
                    let __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = Box::leak(
                        Box::new(<std___cpp2rust_callable_int__ptr__int___int__int_>::zero_init()),
                    );
                    std___cpp2rust_callable_int__ptr__int___int__int_::constructor_2(
                        __p,
                        RvalueRef::bind(temporary!(__tmp_0 = f)),
                    );
                    __p
                },
                __base
            ) as *mut std___cpp2rust_callable_base_int__int_
        };
    }
    unsafe fn make_17_struct_Tag(
        f: RvalueRef<Tag_>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut Tag_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_Tag__int__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_Tag__int__int_>::zero_init(),
                ));
                std___cpp2rust_callable_Tag__int__int_::constructor_2(__p, RvalueRef::bind(f));
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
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
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: Option<unsafe fn(i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                c"St19__cpp2rust_callableIPFiiEiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_int__ptr__int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::call(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_int__ptr__int___int__int_,
                        __base
                    )
                        as *mut std___cpp2rust_callable_int__ptr__int___int__int_),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::clone(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_int__ptr__int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int__ptr__int___int__int_,
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_int__ptr__int___int__int_::type_(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_int__ptr__int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_int__ptr__int___int__int_,
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_,
                __base
            ) as *mut std___cpp2rust_callable_base_int__int_),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_int__ptr__int___int__int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<Option<unsafe fn(i32) -> i32>>>,
    ) {
        let f = f.as_ptr() as *const Option<unsafe fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Option<unsafe fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
        {
            return ((*this).f_).unwrap()(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_int__ptr__int___int__int_ = Box::leak(
                    Box::new(<std___cpp2rust_callable_int__ptr__int___int__int_>::zero_init()),
                );
                std___cpp2rust_callable_int__ptr__int___int__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&((*this).f_)),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_;
        return LvalueRef::bind(
            (type_info_of_0(c"PFiiE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
        return &mut ((*this).f_) as *mut Option<unsafe fn(i32) -> i32>;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_int__ptr__int___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_int__ptr__int___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_Tag__int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: Tag_,
}
impl std___cpp2rust_callable_Tag__int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_Tag__int__int_>(
                c"St19__cpp2rust_callableI3TagiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_Tag__int__int_, __base)
                    as *mut std___cpp2rust_callable_Tag__int__int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Tag__int__int_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_Tag__int__int_, __base)
                    as *mut std___cpp2rust_callable_Tag__int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_callable_Tag__int__int_, __base)
                    as *mut std___cpp2rust_callable_Tag__int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_Tag__int__int_::call(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_Tag__int__int_,
                        __base
                    )
                        as *mut std___cpp2rust_callable_Tag__int__int_),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_Tag__int__int_::clone(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                    std___cpp2rust_callable_Tag__int__int_,
                    __base
                )
                    as *const std___cpp2rust_callable_Tag__int__int_))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_Tag__int__int_::type_(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                    std___cpp2rust_callable_Tag__int__int_,
                    __base
                )
                    as *const std___cpp2rust_callable_Tag__int__int_))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_Tag__int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_callable_Tag__int__int_,
                __base
            ) as *mut std___cpp2rust_callable_base_int__int_),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_Tag__int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_Tag__int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_Tag__int__int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_Tag__int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_Tag__int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<Tag_>>) {
        let f = f.as_ptr() as *const Tag_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Tag_>) {
        let f = f.as_ptr() as *mut Tag_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_Tag__int__int_;
        {
            return Tag_::operator_call(LvalueRef::bind(&raw const (*this).f_), args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_Tag__int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_Tag__int__int_ = Box::leak(Box::new(
                    <std___cpp2rust_callable_Tag__int__int_>::zero_init(),
                ));
                std___cpp2rust_callable_Tag__int__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___cpp2rust_callable_Tag__int__int_;
        return LvalueRef::bind((type_info_of_0(c"3Tag".as_ptr())).as_ptr() as *const std_type_info);
    }
    pub unsafe fn object(this: LvalueRef<Self>) -> *mut Tag_ {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_Tag__int__int_;
        return &mut (*this).f_ as *mut Tag_;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_Tag__int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_Tag__int__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_Tag__int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_time_fields {
    pub has_half: bool,
    pub is_afternoon: bool,
    pub has_century: bool,
    pub has_short_year: bool,
    pub has_month: bool,
    pub has_day: bool,
    pub has_weekday: bool,
    pub has_yearday: bool,
    pub completes: bool,
    pub week_kind: libc::c_char,
    pub week: i32,
    pub century: i32,
    pub short_year: i32,
}
impl std___cpp2rust_time_fields {
    pub unsafe fn __add(
        this: LvalueRef<Self>,
        mut kind: libc::c_char,
        time: LvalueRef<::libc::tm>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_time_fields;
        let time = time.as_ptr() as *mut ::libc::tm;
        'switch: {
            match { kind as i32 } {
                __v if __v == (('p' as libc::c_char) as i32)
                    || __v == (('r' as libc::c_char) as i32) =>
                {
                    (*this).has_half = true;
                    (*this).is_afternoon = ((*time).tm_hour) >= (12);
                    break 'switch;
                }
                __v if __v == (('I' as libc::c_char) as i32)
                    || __v == (('l' as libc::c_char) as i32) =>
                {
                    if ((*this).has_half) && ((*this).is_afternoon) {
                        (*time).tm_hour = (((*time).tm_hour) % (12)) + (12);
                    }
                    break 'switch;
                }
                __v if __v == (('C' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    (*this).has_century = true;
                    (*this).century = (((*time).tm_year) + (1900)) / (100);
                    if (*this).has_short_year {
                        (*time).tm_year += (*this).short_year;
                    }
                    break 'switch;
                }
                __v if __v == (('y' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    (*this).has_short_year = true;
                    (*this).short_year = (((*time).tm_year) + (1900)) % (100);
                    if (*this).has_century {
                        (*time).tm_year =
                            ((((*this).century) * (100)) + ((*this).short_year)) - (1900);
                    }
                    break 'switch;
                }
                __v if __v == (('Y' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    break 'switch;
                }
                __v if __v == (('b' as libc::c_char) as i32)
                    || __v == (('B' as libc::c_char) as i32)
                    || __v == (('h' as libc::c_char) as i32)
                    || __v == (('m' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_month = true;
                        (*this).has_month
                    };
                    break 'switch;
                }
                __v if __v == (('d' as libc::c_char) as i32)
                    || __v == (('e' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_day = true;
                        (*this).has_day
                    };
                    break 'switch;
                }
                __v if __v == (('a' as libc::c_char) as i32)
                    || __v == (('A' as libc::c_char) as i32)
                    || __v == (('u' as libc::c_char) as i32)
                    || __v == (('w' as libc::c_char) as i32) =>
                {
                    (*this).has_weekday = true;
                    break 'switch;
                }
                __v if __v == (('j' as libc::c_char) as i32) => {
                    (*this).has_yearday = true;
                    break 'switch;
                }
                __v if __v == (('U' as libc::c_char) as i32)
                    || __v == (('W' as libc::c_char) as i32) =>
                {
                    (*this).week_kind = kind;
                    break 'switch;
                }
                __v if __v == (('D' as libc::c_char) as i32)
                    || __v == (('F' as libc::c_char) as i32)
                    || __v == (('c' as libc::c_char) as i32)
                    || __v == (('x' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_month = {
                            (*this).has_day = true;
                            (*this).has_day
                        };
                        (*this).has_month
                    };
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    pub unsafe fn __complete(this: LvalueRef<Self>, time: LvalueRef<::libc::tm>) {
        let this = this.as_ptr() as *mut std___cpp2rust_time_fields;
        let time = time.as_ptr() as *mut ::libc::tm;
        let mut year: i64 = ((*time).tm_year as i64) + (1900_i64);
        let mut is_leap: bool = (((year) % (4_i64)) == (0_i64))
            && ((((year) % (100_i64)) != (0_i64)) || (((year) % (400_i64)) == (0_i64)));
        let mut has_date: bool = ((*this).has_month) && ((*this).has_day);
        if (((*this).week_kind as i32) != (0)) && ((*this).has_weekday) && (!((*this).has_yearday))
        {
            let mut start: i32 = if ((*this).week_kind as i32) == (('U' as libc::c_char) as i32) {
                0
            } else {
                1
            };
            (*time).tm_yday =
                (((((7) + (start)) - (std___cpp2rust_time_fields::__weekday(year, 0))) % (7))
                    + ((((*this).week) - (1)) * (7)))
                    + (((((*time).tm_wday) - (start)) + (7)) % (7));
            (*this).has_yearday = true;
        } else if !((*this).completes) {
            return;
        }
        if (!(has_date)) && ((*this).has_yearday) {
            let mut month: i32 = 0;
            let mut days: i32 = (*time).tm_yday;
            'loop_: while ((month) < (11))
                && ((days) >= (std___cpp2rust_time_fields::__days_of(month, is_leap)))
            {
                days -= std___cpp2rust_time_fields::__days_of(month, is_leap);
                month.prefix_inc();
            }
            if !((*this).has_month) {
                (*time).tm_mon = month;
            }
            if !((*this).has_day) {
                (*time).tm_mday = (days) + (1);
            }
        }
        if (((*time).tm_mon) < (0)) || (((*time).tm_mon) > (11)) {
            return;
        }
        let mut days: i32 = ((*time).tm_mday) - (1);
        {
            let mut month: i32 = 0;
            'loop_: while (month) < ((*time).tm_mon) {
                'for_body: {
                    days += std___cpp2rust_time_fields::__days_of(month, is_leap);
                }
                month.prefix_inc();
            }
        }
        if !((*this).has_weekday) {
            (*time).tm_wday = std___cpp2rust_time_fields::__weekday(year, days);
        }
        if !((*this).has_yearday) {
            (*time).tm_yday = days;
        }
    }
    pub unsafe fn __weekday(mut year: i64, mut yearday: i32) -> i32 {
        let mut before: i64 = (year) + (399_i64);
        return (((((((before) + ((before) / (4_i64))) - ((before) / (100_i64)))
            + ((before) / (400_i64)))
            + (1_i64))
            + (yearday as i64))
            % (7_i64)) as i32;
    }
    pub unsafe fn __days_of(mut month: i32, mut is_leap: bool) -> i32 {
        return if (month) == (1) {
            if is_leap { 29 } else { 28 }
        } else {
            (31) - ((((month) == (3)) || ((month) == (5)) || ((month) == (8)) || ((month) == (10)))
                as i32)
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_time_fields {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_time_fields {
                has_half: false,
                is_afternoon: false,
                has_century: false,
                has_short_year: false,
                has_month: false,
                has_day: false,
                has_weekday: false,
                has_yearday: false,
                completes: false,
                week_kind: (0 as libc::c_char),
                week: 0,
                century: 0,
                short_year: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = 0 as libc::c_char);
                char_traits_eq_2(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_change_flags {
    pub flags: i32,
    pub mask: i32,
}
pub unsafe fn operator_shl_3(
    stream: LvalueRef<Stream>,
    mut change: std___cpp2rust_change_flags,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    (*stream).set_flags(change.flags, change.mask);
    return LvalueRef::bind(stream);
}
pub unsafe fn setiosflags_4(mut mask: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: mask,
        mask: mask,
    };
}
pub unsafe fn resetiosflags_5(mut mask: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: ((0) as i32),
        mask: mask,
    };
}
pub unsafe fn setbase_6(mut base: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: if (base) == (8) {
            Stream::OCT
        } else {
            if (base) == (10) {
                Stream::DEC
            } else {
                if (base) == (16) {
                    Stream::HEX
                } else {
                    (0) as i32
                }
            }
        },
        mask: ((Stream::OCT) | (Stream::DEC)) | (Stream::HEX),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_put_time {
    pub time: *const ::libc::tm,
    pub format: *const libc::c_char,
}
pub unsafe fn put_time_7(
    mut time: *const ::libc::tm,
    mut format: *const libc::c_char,
) -> std___cpp2rust_put_time {
    return std___cpp2rust_put_time {
        time: time,
        format: format,
    };
}
pub unsafe fn operator_shl_8(
    stream: LvalueRef<Stream>,
    put: LvalueRef<Const<std___cpp2rust_put_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let put = put.as_ptr() as *const std___cpp2rust_put_time;
    let mut format: Vec<libc::c_char> = {
        let mut __tmp_2 = { (*put).format };
        std::slice::from_raw_parts(
            __tmp_2,
            (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_format = DestroyGuard::new(&raw mut format);
    {
        (format).pop();
        (format).push(' ' as libc::c_char);
        (format).push(0)
    };
    let mut text: Vec<libc::c_char> = vec!['\0' as libc::c_char; (128_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut size: usize = libc::strftime(
        &mut text[0_usize] as *mut libc::c_char,
        (text).len() - 1,
        (format).as_ptr(),
        (*put).time,
    );
    'loop_: while (size) == (0_usize) {
        {
            let mut __tmp_3 = { (2_usize).wrapping_mul((text).len() - 1) };
            (text).pop();
            (text).resize((__tmp_3) as usize, 0);
            (text).push(0)
        };
        size = libc::strftime(
            &mut text[0_usize] as *mut libc::c_char,
            (text).len() - 1,
            (format).as_ptr(),
            (*put).time,
        );
    }
    {
        let mut __tmp_4 = { ((text).as_mut_ptr()).cast_const() };
        (*stream).write_bytes(::std::slice::from_raw_parts(
            (__tmp_4) as *const u8,
            (((size).wrapping_sub(1_usize)) as i64) as usize,
        ));
    };
    return LvalueRef::bind(stream);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_get_time {
    pub time: *mut ::libc::tm,
    pub format: *const libc::c_char,
}
pub unsafe fn get_time_9(
    mut time: *mut ::libc::tm,
    mut format: *const libc::c_char,
) -> std___cpp2rust_get_time {
    return std___cpp2rust_get_time {
        time: time,
        format: format,
    };
}
pub unsafe fn __cpp2rust_skip_spaces_10(stream: LvalueRef<Stream>) {
    let stream = stream.as_ptr() as *mut Stream;
    'loop_: while ((*stream).is_good()) && (libcc2rs::ctype::isspace((*stream).peek()) != 0) {
        (*stream).get();
    }
}
pub unsafe fn __cpp2rust_get_number_11(
    stream: LvalueRef<Stream>,
    mut digits: i32,
    mut min: i32,
    mut max: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut i32;
    let mut number: i32 = 0;
    let mut read: i32 = 0;
    'loop_: while ((read) < (digits))
        && ((*stream).is_good())
        && (libcc2rs::ctype::isdigit((*stream).peek()) != 0)
    {
        if (((10) * (number)) + (((*stream).peek()) - (('0' as libc::c_char) as i32))) > (max) {
            return false;
        }
        number = ((10) * (number)) + (((*stream).get()) - (('0' as libc::c_char) as i32));
        read.prefix_inc();
    }
    if ((read) == (0)) || ((number) < (min)) {
        return false;
    }
    (*value) = number;
    return true;
}
pub unsafe fn __cpp2rust_get_name_12(
    stream: LvalueRef<Stream>,
    mut names: *const *const libc::c_char,
    mut count: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut i32;
    let mut name: Vec<libc::c_char> = vec![0];
    let _dtor_name = DestroyGuard::new(&raw mut name);
    'loop_: while ((*stream).is_good()) && (libcc2rs::ctype::isalpha((*stream).peek()) != 0) {
        {
            let mut __tmp_5 = { (libcc2rs::ctype::tolower((*stream).get())) as libc::c_char };
            (name).pop();
            (name).push(__tmp_5);
            (name).push(0)
        };
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (count) {
            'for_body: {
                let mut candidate: Vec<libc::c_char> = {
                    let mut __tmp_6 = { *names.offset((i) as isize) };
                    std::slice::from_raw_parts(
                        __tmp_6,
                        (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                };
                let _dtor_candidate = DestroyGuard::new(&raw mut candidate);
                if {
                    temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ((&name) == (&candidate))
                        || (((count) != (2))
                            && ((&name)
                                == (&(*temporary!(
                                    __tmp_7 = {
                                        let __range = (0_usize)
                                            ..::std::cmp::min(
                                                (0_usize).saturating_add(3_usize),
                                                (candidate).len() - 1,
                                            );
                                        let mut __tmp1 = (candidate)[__range].to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }
                                )))))
                } {
                    (*value) = i;
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_time_reader {
    pub stream: *mut Stream,
    pub time: *mut ::libc::tm,
    pub afternoon: bool,
    pub half_day: bool,
    pub fields: std___cpp2rust_time_fields,
}
impl std___cpp2rust_time_reader {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        time: LvalueRef<::libc::tm>,
    ) {
        let stream = stream.as_ptr() as *mut Stream;
        let time = time.as_ptr() as *mut ::libc::tm;
        (&raw mut (*this).stream).write(stream);
        (&raw mut (*this).time).write(time);
        (&raw mut (*this).afternoon).write(false);
        (&raw mut (*this).half_day).write(false);
        (&raw mut (*this).fields).write(<std___cpp2rust_time_fields>::default());
    }
    pub unsafe fn read(this: LvalueRef<Self>, mut format: *const libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_time_reader;
        let mut value: i32 = 0;
        'loop_: while ((*format) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if libcc2rs::ctype::isspace(((*format) as u8) as i32) != 0 {
                    __cpp2rust_skip_spaces_10(LvalueRef::bind((*this).stream));
                    break 'for_body;
                }
                if ((*format) as i32) != (('%' as libc::c_char) as i32) {
                    if (libcc2rs::ctype::tolower((*(*this).stream).peek()))
                        != (libcc2rs::ctype::tolower(((*format) as u8) as i32))
                    {
                        return false;
                    }
                    (*(*this).stream).get();
                    break 'for_body;
                }
                format.prefix_inc();
                if (((*format) as i32) == (('E' as libc::c_char) as i32))
                    || (((*format) as i32) == (('O' as libc::c_char) as i32))
                {
                    format.prefix_inc();
                }
                let mut good: bool = true;
                switch!(match (*format) as i32 {
                    __v if __v == (('a' as libc::c_char) as i32)
                        || __v == (('A' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_wday;
                            __cpp2rust_get_name_12(
                                LvalueRef::bind(_stream),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut days_14)).as_ptr(),
                                7,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('b' as libc::c_char) as i32)
                        || __v == (('B' as libc::c_char) as i32)
                        || __v == (('h' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_mon;
                            __cpp2rust_get_name_12(
                                LvalueRef::bind(_stream),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut months_13))
                                    .as_ptr(),
                                12,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('c' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%a %b %e %T %Y".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('C' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            2,
                            0,
                            99,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = ((value) * (100)) - (1900);
                        }
                        break;
                    }
                    __v if __v == (('d' as libc::c_char) as i32)
                        || __v == (('e' as libc::c_char) as i32) =>
                    {
                        __cpp2rust_skip_spaces_10(LvalueRef::bind((*this).stream));
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_mday;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                2,
                                1,
                                31,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('D' as libc::c_char) as i32)
                        || __v == (('x' as libc::c_char) as i32) =>
                    {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%m/%d/%y".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('F' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%Y-%m-%d".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('H' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_hour;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                23,
                                LvalueRef::bind(_value),
                            )
                        };
                        (*this).half_day = false;
                        break;
                    }
                    __v if __v == (('I' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            2,
                            1,
                            12,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_hour = (value) % (12);
                        }
                        (*this).half_day = true;
                        break;
                    }
                    __v if __v == (('j' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            3,
                            1,
                            366,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_yday = (value) - (1);
                        }
                        break;
                    }
                    __v if __v == (('m' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            2,
                            1,
                            12,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_mon = (value) - (1);
                        }
                        break;
                    }
                    __v if __v == (('M' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_min;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                59,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('n' as libc::c_char) as i32)
                        || __v == (('t' as libc::c_char) as i32) =>
                    {
                        __cpp2rust_skip_spaces_10(LvalueRef::bind((*this).stream));
                        break;
                    }
                    __v if __v == (('p' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_name_12(
                            LvalueRef::bind((*this).stream),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut halves_15)).as_ptr(),
                            2,
                            LvalueRef::bind(&mut value),
                        );
                        (*this).afternoon = (value) == (1);
                        break;
                    }
                    __v if __v == (('r' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%I:%M:%S %p".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('R' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%H:%M".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('S' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_sec;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                60,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('T' as libc::c_char) as i32)
                        || __v == (('X' as libc::c_char) as i32) =>
                    {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%H:%M:%S".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('U' as libc::c_char) as i32)
                        || __v == (('W' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*this).fields.week;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                53,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('u' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            1,
                            1,
                            7,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_wday = (value) % (7);
                        }
                        break;
                    }
                    __v if __v == (('w' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_wday;
                            __cpp2rust_get_number_11(
                                LvalueRef::bind(_stream),
                                1,
                                0,
                                6,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('y' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            2,
                            0,
                            99,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = if (value) < (69) {
                                (value) + (100)
                            } else {
                                value
                            };
                        }
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i) < (2))
                                && (good)
                                && ((*(*this).stream).is_good())
                                && (libcc2rs::ctype::isdigit((*(*this).stream).peek()) != 0)
                            {
                                'for_body: {
                                    value = ((10) * (value))
                                        + (((*(*this).stream).get())
                                            - (('0' as libc::c_char) as i32));
                                    (*(*this).time).tm_year = (value) - (1900);
                                }
                                i.prefix_inc();
                            }
                        }
                        break;
                    }
                    __v if __v == (('Y' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_11(
                            LvalueRef::bind((*this).stream),
                            4,
                            0,
                            9999,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = (value) - (1900);
                        }
                        break;
                    }
                    __v if __v == (('%' as libc::c_char) as i32) => {
                        good = ((*(*this).stream).peek()) == (('%' as libc::c_char) as i32);
                        (*(*this).stream).get();
                        break;
                    }
                    _ => {
                        good = false;
                    }
                });
                if !(good) {
                    return false;
                }
                if (((*format) as i32) != (('I' as libc::c_char) as i32))
                    && (((*format) as i32) != (('p' as libc::c_char) as i32))
                    && (((*format) as i32) != (('r' as libc::c_char) as i32))
                {
                    {
                        let _time: *mut ::libc::tm = (*this).time;
                        std___cpp2rust_time_fields::__add(
                            LvalueRef::bind(&raw mut (*this).fields),
                            *format,
                            LvalueRef::bind(_time),
                        )
                    };
                }
            }
            format.prefix_inc();
        }
        return true;
    }
}
pub unsafe fn operator_shr_16(
    stream: LvalueRef<Stream>,
    get: LvalueRef<Const<std___cpp2rust_get_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let get = get.as_ptr() as *const std___cpp2rust_get_time;
    if (*stream).is_good() {
        __cpp2rust_skip_spaces_10(LvalueRef::bind(stream));
    }
    if !((*stream).is_good()) {
        (*stream).set_state(Stream::FAIL);
        return LvalueRef::bind(stream);
    }
    object!(
        reader,
        std___cpp2rust_time_reader::constructor_1(
            LvalueRef::bind(stream),
            LvalueRef::bind(&mut (*(*get).time))
        )
    );
    let mut good: bool =
        std___cpp2rust_time_reader::read(LvalueRef::bind(&raw mut reader), (*get).format);
    if (reader.half_day) && (reader.afternoon) {
        (*(*get).time).tm_hour += 12;
    }
    std___cpp2rust_time_fields::__complete(
        LvalueRef::bind(&raw mut reader.fields),
        LvalueRef::bind(&mut (*(*get).time)),
    );
    if (*stream).is_good() {
        (*stream).peek();
    }
    if !(good) {
        (*stream).set_state(Stream::FAIL);
    }
    return LvalueRef::bind(stream);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_quoted_std_basic_string_char__ptr_ {
    pub string: *mut Vec<libc::c_char>,
    pub delimiter: libc::c_char,
    pub escape: libc::c_char,
}
pub unsafe fn __cpp2rust_put_quoted_17(
    stream: LvalueRef<Stream>,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut delimiter: libc::c_char,
    mut escape: libc::c_char,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    let mut quoted: Vec<libc::c_char> = vec![delimiter; (1_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_quoted = DestroyGuard::new(&raw mut quoted);
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().cast_mut());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*text).as_ptr().add((*text).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char);
            if ((c as i32) == (delimiter as i32)) || ((c as i32) == (escape as i32)) {
                {
                    (quoted).pop();
                    (quoted).push(escape);
                    (quoted).push(0)
                };
            }
            {
                (quoted).pop();
                (quoted).push(c);
                (quoted).push(0)
            };
        }
    }
    {
        (quoted).pop();
        (quoted).push(delimiter);
        (quoted).push(0)
    };
    {
        (*stream).put_str(&string_bytes(&quoted));
    };
}
pub unsafe fn __cpp2rust_put_quoted_18(
    stream: LvalueRef<Stream>,
    text: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut delimiter: libc::c_char,
    mut escape: libc::c_char,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let text = text.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let mut quoted: Vec<libc::c_char> = vec![delimiter; (1_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_quoted = DestroyGuard::new(&raw mut quoted);
    {
        let mut __begin0: *const libc::c_char =
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const (*text),
            ));
        let mut __end0: *const libc::c_char =
            std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                &raw const (*text),
            ));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char = *__begin0;
            if ((c as i32) == (delimiter as i32)) || ((c as i32) == (escape as i32)) {
                {
                    (quoted).pop();
                    (quoted).push(escape);
                    (quoted).push(0)
                };
            }
            {
                (quoted).pop();
                (quoted).push(c);
                (quoted).push(0)
            };
        }
    }
    {
        (quoted).pop();
        (quoted).push(delimiter);
        (quoted).push(0)
    };
    {
        (*stream).put_str(&string_bytes(&quoted));
    };
}
pub unsafe fn operator_shl_19(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_std_basic_string_char__ptr_>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let quoted = quoted.as_ptr() as *const std___cpp2rust_quoted_std_basic_string_char__ptr_;
    {
        let _text: *const Vec<libc::c_char> = &(*(*quoted).string);
        let _delimiter: libc::c_char = (*quoted).delimiter;
        let _escape: libc::c_char = (*quoted).escape;
        __cpp2rust_put_quoted_17(
            LvalueRef::bind(stream),
            LvalueRef::bind(_text),
            _delimiter,
            _escape,
        )
    };
    return LvalueRef::bind(stream);
}
pub unsafe fn operator_shr_20(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_std_basic_string_char__ptr_>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let quoted = quoted.as_ptr() as *const std___cpp2rust_quoted_std_basic_string_char__ptr_;
    if (((*stream).flags()) & (Stream::SKIPWS)) != (0) {
        __cpp2rust_skip_spaces_10(LvalueRef::bind(stream));
    }
    if (!((*stream).is_good())) || (((*stream).peek()) != ((*quoted).delimiter as i32)) {
        {
            (*stream).extract_string(&mut (*(*quoted).string));
        };
        return LvalueRef::bind(stream);
    }
    (*stream).get();
    {
        let mut __tmp_8 = { (*quoted).string };
        (*__tmp_8).clear();
        (*__tmp_8).push(0)
    };
    let mut c: libc::c_char = 0 as libc::c_char;
    'loop_: while (!(*{
        (*stream).get_char(&mut c);
        &mut (*stream)
    })
    .is_failed())
        && ((c as i32) != ((*quoted).delimiter as i32))
    {
        if ((c as i32) == ((*quoted).escape as i32))
            && ((*{
                (*stream).get_char(&mut c);
                &mut (*stream)
            })
            .is_failed())
        {
            break;
        }
        {
            let mut __tmp_9 = { (*quoted).string };
            let mut __tmp_10 = { c };
            (*__tmp_9).pop();
            (*__tmp_9).push(__tmp_10);
            (*__tmp_9).push(0)
        };
    }
    return LvalueRef::bind(stream);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_quoted_chars {
    pub string: *const libc::c_char,
    pub delimiter: libc::c_char,
    pub escape: libc::c_char,
}
pub unsafe fn operator_shl_21(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_chars>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let quoted = quoted.as_ptr() as *const std___cpp2rust_quoted_chars;
    {
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_11 = {
                    let mut __tmp_12 = { (*quoted).string };
                    std::slice::from_raw_parts(
                        __tmp_12,
                        (0..).take_while(|&i| *(__tmp_12).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            );
            let _delimiter: libc::c_char = (*quoted).delimiter;
            let _escape: libc::c_char = (*quoted).escape;
            __cpp2rust_put_quoted_17(
                LvalueRef::bind(stream),
                LvalueRef::bind(&mut __tmp_11),
                _delimiter,
                _escape,
            )
        }
    };
    return LvalueRef::bind(stream);
}
pub unsafe fn quoted_22(
    mut text: *const libc::c_char,
    mut delimiter: libc::c_char,
    mut escape: libc::c_char,
) -> std___cpp2rust_quoted_chars {
    return std___cpp2rust_quoted_chars {
        string: text,
        delimiter: delimiter,
        escape: escape,
    };
}
pub unsafe fn quoted_23(
    text: LvalueRef<Vec<libc::c_char>>,
    mut delimiter: libc::c_char,
    mut escape: libc::c_char,
) -> std___cpp2rust_quoted_std_basic_string_char__ptr_ {
    let text = text.as_ptr() as *mut Vec<libc::c_char>;
    return std___cpp2rust_quoted_std_basic_string_char__ptr_ {
        string: (text),
        delimiter: delimiter,
        escape: escape,
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_quoted_view {
    pub string: std_basic_string_view_char__std_char_traits_char__,
    pub delimiter: libc::c_char,
    pub escape: libc::c_char,
}
impl std___cpp2rust_quoted_view {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_quoted_view {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_quoted_view {
                string: <std_basic_string_view_char__std_char_traits_char__>::default(),
                delimiter: (0 as libc::c_char),
                escape: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn operator_shl_24(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_view>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let quoted = quoted.as_ptr() as *const std___cpp2rust_quoted_view;
    {
        let _text: *const std_basic_string_view_char__std_char_traits_char__ = &(*quoted).string;
        let _delimiter: libc::c_char = (*quoted).delimiter;
        let _escape: libc::c_char = (*quoted).escape;
        __cpp2rust_put_quoted_18(
            LvalueRef::bind(stream),
            LvalueRef::bind(_text),
            _delimiter,
            _escape,
        )
    };
    return LvalueRef::bind(stream);
}
pub unsafe fn quoted_25(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut delimiter: libc::c_char,
    mut escape: libc::c_char,
) -> std___cpp2rust_quoted_view {
    return std___cpp2rust_quoted_view {
        string: text,
        delimiter: delimiter,
        escape: escape,
    };
}
static mut months_13: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"january".as_ptr(),
            c"february".as_ptr(),
            c"march".as_ptr(),
            c"april".as_ptr(),
            c"may".as_ptr(),
            c"june".as_ptr(),
            c"july".as_ptr(),
            c"august".as_ptr(),
            c"september".as_ptr(),
            c"october".as_ptr(),
            c"november".as_ptr(),
            c"december".as_ptr(),
        ]
    });
static mut days_14: std::cell::LazyCell<[*const libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"sunday".as_ptr(),
            c"monday".as_ptr(),
            c"tuesday".as_ptr(),
            c"wednesday".as_ptr(),
            c"thursday".as_ptr(),
            c"friday".as_ptr(),
            c"saturday".as_ptr(),
        ]
    });
static mut halves_15: std::cell::LazyCell<[*const libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [c"am".as_ptr(), c"pm".as_ptr()] });
pub unsafe fn twice_26(mut x: i32) -> i32 {
    return (2) * (x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tag_ {
    pub v: i32,
}
impl Tag_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *const Tag_;
        return (x) + ((*this).v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ss: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_ss = DestroyGuard::new(&raw mut ss);
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"a \"q\" \\ b".as_ptr(),
        (0..)
            .take_while(|&i| *(c"a \"q\" \\ b".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut t: Vec<libc::c_char> = vec![0];
    let _dtor_t = DestroyGuard::new(&raw mut t);
    {
        temporary!(__tmp_14: std___cpp2rust_quoted_std_basic_string_char__ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std___cpp2rust_quoted_chars = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std___cpp2rust_quoted_view = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut (*(({
                let _stream: *mut Stream = &mut (*match ((({
                    let _stream: *mut Stream = &mut ss;
                    temporary!(
                        __tmp_14 = quoted_23(
                            LvalueRef::bind(&mut s),
                            '\"' as libc::c_char,
                            '\\' as libc::c_char,
                        )
                    );
                    operator_shl_19(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_14))
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream,)
                {
                    (__tmp_13,) => {
                        (*__tmp_13).put(' ' as libc::c_char);
                        &mut (*__tmp_13)
                    }
                });
                temporary!(
                    __tmp_15 =
                        quoted_22(c"lit".as_ptr(), '\"' as libc::c_char, '\\' as libc::c_char,)
                );
                operator_shl_21(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_15))
            })
            .as_ptr() as *mut Stream));
            temporary!(
                __tmp_16 = quoted_25(
                    {
                        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                            ZeroInitialization::zero_init();
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            &raw mut __v,
                            c"v\'w".as_ptr(),
                        );
                        __v
                    },
                    '\'' as libc::c_char,
                    '\\' as libc::c_char,
                )
            );
            operator_shl_24(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_16))
        }
    };
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*temporary!(__tmp_17 = bytes_to_string((ss).contents().to_vec()))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_18: std___cpp2rust_quoted_std_basic_string_char__ptr_ = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut ss;
            temporary!(
                __tmp_18 = quoted_23(
                    LvalueRef::bind(&mut t),
                    '\"' as libc::c_char,
                    '\\' as libc::c_char,
                )
            );
            operator_shr_20(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_18))
        }
    };
    {
        {
            let mut __tmp_19 = { (&s) == (&t) };
            (*libcc2rs::cout_unsafe()).put(__tmp_19);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut word: Vec<libc::c_char> = vec![0];
    let _dtor_word = DestroyGuard::new(&raw mut word);
    let mut in_: Stream = {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_20 =
                        std::slice::from_raw_parts(
                            c"  plain \"two words\" \"open".as_ptr(),
                            (0..)
                                .take_while(
                                    |&i| *(c"  plain \"two words\" \"open".as_ptr()).add(i) != 0
                                )
                                .count()
                                + 1
                        )
                        .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    {
        temporary!(__tmp_21: std___cpp2rust_quoted_std_basic_string_char__ptr_ = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut in_;
            temporary!(
                __tmp_21 = quoted_23(
                    LvalueRef::bind(&mut word),
                    '\"' as libc::c_char,
                    '\\' as libc::c_char,
                )
            );
            operator_shr_20(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_21))
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&word));
        };
        {
            (*libcc2rs::cout_unsafe()).put('|' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_22: std___cpp2rust_quoted_std_basic_string_char__ptr_ = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut in_;
            temporary!(
                __tmp_22 = quoted_23(
                    LvalueRef::bind(&mut word),
                    '\"' as libc::c_char,
                    '\\' as libc::c_char,
                )
            );
            operator_shr_20(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_22))
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&word));
        };
        {
            (*libcc2rs::cout_unsafe()).put('|' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_23: std___cpp2rust_quoted_std_basic_string_char__ptr_ = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut in_;
            temporary!(
                __tmp_23 = quoted_23(
                    LvalueRef::bind(&mut word),
                    '\"' as libc::c_char,
                    '\\' as libc::c_char,
                )
            );
            operator_shr_20(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_23))
        }
    };
    {
        match ({
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&word));
            };
            {
                (*libcc2rs::cout_unsafe()).put('|' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_24,) => {
                (*__tmp_24).put((in_).is_failed());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __chain0: *mut Stream = &mut (*(({
            let _stream: *mut Stream = &mut (*match ((({
                let _stream: *mut Stream = &mut (*(({
                    let _stream: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                    operator_shl_3(
                        LvalueRef::bind(_stream),
                        setiosflags_4((Stream::SHOWBASE) | (Stream::UPPERCASE)),
                    )
                })
                .as_ptr() as *mut Stream));
                operator_shl_3(LvalueRef::bind(_stream), setbase_6(16))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_25,) => {
                    (*__tmp_25).put(255);
                    &mut (*__tmp_25)
                }
            });
            let _change: std___cpp2rust_change_flags = resetiosflags_5(Stream::SHOWBASE);
            operator_shl_3(LvalueRef::bind(_stream), _change)
        })
        .as_ptr() as *mut Stream));
        match (match (match (match (match (match (match (match (match ((({
            let _stream: *mut Stream = &mut (*match (match ((({
                let _stream: *mut Stream = &mut (*match ({
                    (*__chain0).put(' ' as libc::c_char);
                    &raw mut (*__chain0)
                } as *mut Stream,)
                {
                    (__tmp_37,) => {
                        (*__tmp_37).put(255);
                        &mut (*__tmp_37)
                    }
                });
                operator_shl_3(LvalueRef::bind(_stream), setbase_6(8))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_36,) => {
                    (*__tmp_36).put(' ' as libc::c_char);
                    &raw mut (*__tmp_36)
                }
            } as *mut Stream,)
            {
                (__tmp_35,) => {
                    (*__tmp_35).put(8);
                    &mut (*__tmp_35)
                }
            });
            let _change: std___cpp2rust_change_flags = setbase_6(10);
            operator_shl_3(LvalueRef::bind(_stream), _change)
        })
        .as_ptr()
            as *mut Stream)
            as *mut Stream,)
        {
            (__tmp_34,) => {
                (*__tmp_34).put(' ' as libc::c_char);
                &raw mut (*__tmp_34)
            }
        } as *mut Stream,)
        {
            (__tmp_33,) => {
                (*__tmp_33).put(8);
                &raw mut (*__tmp_33)
            }
        } as *mut Stream,)
        {
            (__tmp_32,) => {
                (*__tmp_32).put(SetWidth(6));
                &raw mut (*__tmp_32)
            }
        } as *mut Stream,)
        {
            (__tmp_31,) => {
                (*__tmp_31).put(SetFill(('*' as libc::c_char) as i8));
                &raw mut (*__tmp_31)
            }
        } as *mut Stream,)
        {
            (__tmp_30,) => {
                (*__tmp_30).put(42);
                &raw mut (*__tmp_30)
            }
        } as *mut Stream,)
        {
            (__tmp_29,) => {
                (*__tmp_29).put(SetPrecision(3));
                &raw mut (*__tmp_29)
            }
        } as *mut Stream,)
        {
            (__tmp_28,) => {
                (*__tmp_28).put(' ' as libc::c_char);
                &raw mut (*__tmp_28)
            }
        } as *mut Stream,)
        {
            (__tmp_27,) => {
                (*__tmp_27).put(3.14159_f64);
                &raw mut (*__tmp_27)
            }
        } as *mut Stream,)
        {
            (__tmp_26,) => {
                (*__tmp_26).put('\n' as libc::c_char);
            }
        };
    }
    let mut tm: ::libc::tm = std::mem::zeroed();
    let mut date: Stream = {
        temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_38 = std::slice::from_raw_parts(
                        c"2024-03-05 17:08:09 Mar".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"2024-03-05 17:08:09 Mar".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_date = DestroyGuard::new(&raw mut date);
    {
        temporary!(__tmp_39: std___cpp2rust_get_time = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut date;
            temporary!(
                __tmp_39 =
                    get_time_9(&mut tm as *mut ::libc::tm, c"%Y-%m-%d %H:%M:%S %b".as_ptr(),)
            );
            operator_shr_16(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_39))
        }
    };
    {
        {
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            (*libcc2rs::cout_unsafe()).put((date).is_failed());
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put(tm.tm_year);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(tm.tm_mon);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(tm.tm_mday);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(tm.tm_hour);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_41: std___cpp2rust_put_time = ZeroInitialization::zero_init());
        match ((({
            let _stream: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            temporary!(
                __tmp_41 = put_time_7(
                    (&raw mut tm as *mut ::libc::tm).cast_const(),
                    c"%d/%m/%Y %H.%M".as_ptr(),
                )
            );
            operator_shl_8(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_41))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_40,) => {
                (*__tmp_40).put('\n' as libc::c_char);
            }
        }
    };
    let mut bad: Stream = {
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_42 = std::slice::from_raw_parts(
                        c"not a date".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"not a date".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_bad = DestroyGuard::new(&raw mut bad);
    {
        temporary!(__tmp_43: std___cpp2rust_get_time = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut bad;
            temporary!(__tmp_43 = get_time_9(&mut tm as *mut ::libc::tm, c"%Y".as_ptr(),));
            operator_shr_16(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_43))
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((bad).is_failed());
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut half: Stream = {
        temporary!(__tmp_44: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_44 = std::slice::from_raw_parts(
                        c"Tue, 05:30 PM".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"Tue, 05:30 PM".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_half = DestroyGuard::new(&raw mut half);
    {
        temporary!(__tmp_45: std___cpp2rust_get_time = ZeroInitialization::zero_init());
        {
            let _stream: *mut Stream = &mut half;
            temporary!(
                __tmp_45 = get_time_9(&mut tm as *mut ::libc::tm, c"%a, %I:%M %p".as_ptr(),)
            );
            operator_shr_16(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_45))
        }
    };
    {
        {
            {
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put(tm.tm_wday);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(tm.tm_hour);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(tm.tm_min);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        f,
        std_function_int__int__::constructor_5_1(Some(twice_26 as unsafe fn(i32) -> i32))
    );
    let mut p: *mut Option<unsafe fn(i32) -> i32> =
        std_function_int__int__::target_15_int__ptr__int_(LvalueRef::bind(&raw mut f));
    match ({
        (*libcc2rs::cout_unsafe())
            .put((!(p).is_null()) && ((*p) == (Some(twice_26 as unsafe fn(i32) -> i32))));
        &raw mut (*libcc2rs::cout_unsafe())
    } as *mut Stream,)
    {
        (__tmp_46,) => {
            (*__tmp_46).put(
                (std_function_int__int__::target_15_struct_Tag(LvalueRef::bind(&raw mut f)))
                    .is_null(),
            );
        }
    };
    {
        temporary!(__tmp_47: Tag_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_47 = Tag_ { v: 5 });
            std_function_int__int__::operator_assign_10_struct_Tag_0(
                LvalueRef::bind(&raw mut f),
                RvalueRef::bind(&mut __tmp_47),
            )
        }
    };
    (*std_function_int__int__::target_15_struct_Tag(LvalueRef::bind(&raw mut f))).v = 7;
    let cf: *const std_function_int__int__ = &f;
    {
        match ({
            let mut __tmp_49 =
                { std_function_int__int__::operator_call(LvalueRef::bind(&raw const f), 1) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_49);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_48,) => {
                (*__tmp_48).put(
                    (*std_function_int__int__::target_16_struct_Tag(LvalueRef::bind(
                        &raw const (*cf),
                    )))
                    .v,
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(v, CxxVector<bool>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([true, false, true,]) as *const bool, 3)))
                .bind_parameter_object(),
        )
    ));
    vector_flip_27(LvalueRef::bind(&mut v));
    match (match ({
        let mut __tmp_52 = { *((v).element(0_usize)) };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_52);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_51,) => {
            (*__tmp_51).put(*((v).element(1_usize)));
            &raw mut (*__tmp_51)
        }
    } as *mut Stream,)
    {
        (__tmp_50,) => {
            (*__tmp_50).put(*((v).element(2_usize)));
        }
    };
    {
        temporary!(__tmp_54: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_54 = (v).element(0_usize)) as *mut *mut bool,) {
            (__tmp_53,) => *(*__tmp_53) = !*(*__tmp_53),
        }
    };
    {
        let mut __tmp_55 = { *((v).element(0_usize)) };
        (*libcc2rs::cout_unsafe()).put(__tmp_55);
    };
    ::std::ptr::swap((v).element(0_usize), (v).element(2_usize));
    match ({
        let mut __tmp_57 = { *((v).element(0_usize)) };
        {
            (*libcc2rs::cout_unsafe()).put(__tmp_57);
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream,)
    {
        (__tmp_56,) => {
            (*__tmp_56).put(*((v).element(2_usize)));
        }
    };
    ::std::ptr::swap((v).element(0_usize), (v).element(2_usize));
    {
        {
            let mut __tmp_58 = { *((v).element(0_usize)) };
            (*libcc2rs::cout_unsafe()).put(__tmp_58);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_32(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_33 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_34);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_34)) = {
        let __p: *mut Node_33 = Box::leak(Box::new(<Node_33>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_34));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_34))).info);
}
pub unsafe fn char_traits_eq_2(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn vector_flip_27(self_: LvalueRef<CxxVector<bool>>) {
    let self_ = self_.as_ptr() as *mut CxxVector<bool>;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*self_).size()) {
            'for_body: {
                {
                    temporary!(__tmp_61: *mut bool = ZeroInitialization::zero_init());
                    match (
                        { !(*((*self_).element(i))) },
                        temporary!(__tmp_61 = (*self_).element(i)) as *mut *mut bool,
                    ) {
                        (mut __tmp_59, __tmp_60) => {
                            *(*__tmp_60) = __tmp_59;
                            *__tmp_60
                        }
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_33 {
    pub info: std_type_info,
    pub next: *mut Node_33,
}
static mut first_34: std::cell::LazyCell<*mut Node_33> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
