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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
pub unsafe fn __cxa_current_exception_type_0() -> *mut std_type_info {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let mut name: *mut libc::c_char = match current_exception_type() {
        Some(name) => c_string_unsafe(name.as_bytes()),
        None => std::ptr::null_mut(),
    };
    if (name).is_null() {
        return std::ptr::null_mut();
    }
    {
        let mut node: *mut Node_1 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_2);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    (name).cast_const(),
                )) == (0)
                {
                    c_free(name as *mut ::libc::c_void);
                    return &mut (*node).info as *mut std_type_info;
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_2)) = {
        let __p: *mut Node_1 = Box::leak(Box::new(<Node_1>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, (name).cast_const());
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_2));
        };
        __p
    };
    return &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_2))).info
        as *mut std_type_info;
}
pub unsafe fn __cxa_bad_cast_3() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
            std_bad_cast::constructor_1(__p);
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn __cxa_throw_bad_array_new_length_4() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_array_new_length =
                Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
            std_bad_array_new_length::constructor_1(__p);
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn __cxa_vec_dtor_5(
    mut array: *mut ::libc::c_void,
    mut count: usize,
    mut size: usize,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) {
    if (destructor).is_none() {
        return;
    }
    let mut object: *mut libc::c_char =
        (array as *mut libc::c_char).offset(((count).wrapping_mul(size)) as isize);
    'loop_: while (count) != (0_usize) {
        count.prefix_dec();
        object = (object).wrapping_sub(size as usize);
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            (destructor).unwrap()(object as *mut ::libc::c_void);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (count) != (0_usize) {
                    count.prefix_dec();
                    object = (object).wrapping_sub(size as usize);
                    (destructor).unwrap()(object as *mut ::libc::c_void);
                }
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
pub unsafe fn __cxa_vec_cleanup_6(
    mut array: *mut ::libc::c_void,
    mut count: usize,
    mut size: usize,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    __cxa_vec_dtor_5(array, count, size, destructor);
}
pub unsafe fn __cxa_vec_ctor_7(
    mut array: *mut ::libc::c_void,
    mut count: usize,
    mut size: usize,
    mut constructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) {
    let mut object: *mut libc::c_char = array as *mut libc::c_char;
    let mut i: usize = 0_usize;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        if !((constructor).is_none()) {
            'loop_: while (i) < (count) {
                'for_body: {
                    (constructor).unwrap()(object as *mut ::libc::c_void);
                    object = (object).wrapping_add(size as usize);
                }
                i.prefix_inc();
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            __cxa_vec_cleanup_6(array, i, size, destructor);
            ::libcc2rs::rethrow();
        }
        _ => unreachable!(),
    };
}
pub unsafe fn __cpp2rust_vec_size_8(
    mut count: usize,
    mut size: usize,
    mut padding: usize,
) -> usize {
    let mut total: usize = 0_usize;
    if (::libcc2rs::mul_overflow_unsafe(count, size, &mut total as *mut usize))
        || (::libcc2rs::add_overflow_unsafe(total, padding, &mut total as *mut usize))
    {
        __cxa_throw_bad_array_new_length_4();
    }
    return total;
}
pub unsafe fn __cpp2rust_vec_construct_9(
    mut base: *mut libc::c_char,
    mut count: usize,
    mut size: usize,
    mut padding: usize,
    mut constructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) -> *mut ::libc::c_void {
    if (padding) != (0_usize) {
        base = (base).wrapping_add(padding as usize);
        (*(base as *mut usize).offset((-1_i32) as isize)) = count;
    }
    __cxa_vec_ctor_7(
        base as *mut ::libc::c_void,
        count,
        size,
        constructor,
        destructor,
    );
    return base as *mut ::libc::c_void;
}
pub unsafe fn __cxa_vec_new2_10(
    mut count: usize,
    mut size: usize,
    mut padding: usize,
    mut constructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut allocate: Option<unsafe fn(usize) -> *mut ::libc::c_void>,
    mut deallocate: Option<unsafe fn(*mut ::libc::c_void)>,
) -> *mut ::libc::c_void {
    let total: usize = __cpp2rust_vec_size_8(count, size, padding);
    let mut base: *mut libc::c_char = (allocate).unwrap()(total) as *mut libc::c_char;
    if (base).is_null() {
        return std::ptr::null_mut();
    }
    match ::libcc2rs::catch::<*mut ::libc::c_void>(&["..."], || unsafe {
        return ::libcc2rs::Flow::Return(__cpp2rust_vec_construct_9(
            base,
            count,
            size,
            padding,
            constructor,
            destructor,
        ));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            (deallocate).unwrap()(base as *mut ::libc::c_void);
            ::libcc2rs::rethrow();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cxa_vec_new_11(
    mut count: usize,
    mut size: usize,
    mut padding: usize,
    mut constructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) -> *mut ::libc::c_void {
    return __cxa_vec_new2_10(
        count,
        size,
        padding,
        constructor,
        destructor,
        Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void),
        Some(c_free as unsafe fn(*mut ::libc::c_void)),
    );
}
pub unsafe fn __cxa_vec_delete2_14(
    mut array: *mut ::libc::c_void,
    mut size: usize,
    mut padding: usize,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
    mut deallocate: Option<unsafe fn(*mut ::libc::c_void)>,
) {
    if (array).is_null() {
        return;
    }
    if (padding) == (0_usize) {
        (deallocate).unwrap()(array);
        return;
    }
    let count: usize = *(array as *mut usize).offset((-1_i32) as isize);
    let mut base: *mut ::libc::c_void =
        (array as *mut libc::c_char).offset(-((padding) as isize)) as *mut ::libc::c_void;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        __cxa_vec_dtor_5(array, count, size, destructor);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            (deallocate).unwrap()(base);
            ::libcc2rs::rethrow();
        }
        _ => unreachable!(),
    };
    (deallocate).unwrap()(base);
}
pub unsafe fn __cxa_vec_delete_15(
    mut array: *mut ::libc::c_void,
    mut size: usize,
    mut padding: usize,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) {
    __cxa_vec_delete2_14(
        array,
        size,
        padding,
        destructor,
        Some(c_free as unsafe fn(*mut ::libc::c_void)),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_1 {
    pub info: std_type_info,
    pub next: *mut Node_1,
}
static mut first_2: std::cell::LazyCell<*mut Node_1> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut in_place_index_16: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut live_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut built_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node {
    pub id: i32,
    pub name: Vec<libc::c_char>,
}
impl Node {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_ptr() as *mut Node;
        (&raw mut (*this).id).write((*_a0).id);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(0_i32);
        (&raw mut (*this).name).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
    }
}
pub unsafe fn make_20(mut p: *mut ::libc::c_void) {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut built_18)) == (3) {
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(7)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
    {
        let __p: *mut Node = (p).cast();
        (__p).write(Node {
            id: (*std::cell::LazyCell::force_mut(&mut *&raw mut built_18)).postfix_inc(),
            name: std::slice::from_raw_parts(
                c"n".as_ptr(),
                (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        });
        __p
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_inc();
}
pub unsafe fn kill_21(mut p: *mut ::libc::c_void) {
    Destructible::destroy(ReferenceBinding::bind_lvalue(p as *mut Node));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_dec();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut built_18)) = -10_i32;
    let mut a: *mut Node = __cxa_vec_new_11(
        4_usize,
        ::std::mem::size_of::<Node>(),
        16_usize,
        Some(make_20 as unsafe fn(*mut ::libc::c_void)),
        Some(kill_21 as unsafe fn(*mut ::libc::c_void)),
    ) as *mut Node;
    libc::printf(
        c"%d %d %zu\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut live_17),
        (*a.offset((2) as isize)).id,
        *(a as *mut usize).offset((-1_i32) as isize),
    );
    __cxa_vec_delete_15(
        a as *mut ::libc::c_void,
        ::std::mem::size_of::<Node>(),
        16_usize,
        Some(kill_21 as unsafe fn(*mut ::libc::c_void)),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut live_17),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut built_18)) = 0;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        __cxa_vec_new_11(
            5_usize,
            ::std::mem::size_of::<Node>(),
            16_usize,
            Some(make_20 as unsafe fn(*mut ::libc::c_void)),
            Some(kill_21 as unsafe fn(*mut ::libc::c_void)),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = *__thrown;
                libc::printf(
                    c"%d %d\n".as_ptr() as *const libc::c_char,
                    e,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut live_17),
                );
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_type_info::name(LvalueRef::bind(
                        &raw const (*(__cxa_current_exception_type_0()).cast_const()),
                    )),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((__cxa_current_exception_type_0()).is_null()) as i32,
    );
    match ::libcc2rs::catch::<()>(&["St8bad_cast"], || unsafe {
        __cxa_bad_cast_3();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_cast>("St8bad_cast") {
                let e: *mut std_bad_cast = __thrown;
                libc::puts(std_bad_cast::what_virtual(LvalueRef::bind(&raw const (*e))));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_16);
    std::cell::LazyCell::force(&*&raw const live_17);
    std::cell::LazyCell::force(&*&raw const built_18);
}
