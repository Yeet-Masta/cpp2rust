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
pub struct __jmp_buf_tag {
    pub __target: [u64; 2],
    pub __mask_was_saved: i32,
    pub __saved_mask: u64,
}
pub unsafe fn __cpp2rust_save_mask_0(mut env: *mut __jmp_buf_tag, mut save: i32) -> *mut u64 {
    (*env).__mask_was_saved = save;
    if save != 0 {
        let mut error: i32 = 0;
        (*env).__saved_mask = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    return (*env).__target.as_mut_ptr();
}
pub unsafe fn longjmp_1(mut env: *mut __jmp_buf_tag, mut value: i32) {
    if (*env).__mask_was_saved != 0 {
        let mut error: i32 = 0;
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, (*env).__saved_mask);
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        (*env).__target[(0) as usize],
        (*env).__target[(1) as usize],
        value,
    );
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0__1__2_ {
    __empty: EmptyObject,
}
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct my_vec_Tr_ {
    b: *mut Tr,
    e: *mut Tr,
    c: *mut Tr,
}
impl my_vec_Tr_ {
    unsafe fn raw_(mut n: usize) -> *mut Tr {
        return throwing_operator_New_3(
            (n as u64).wrapping_mul(::std::mem::size_of::<Tr>() as u64) as usize
        ) as *mut Tr;
    }
    unsafe fn grow(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        let mut n: usize = my_vec_Tr_::size(LvalueRef::bind((this).cast_const()));
        let mut k: usize = if n != 0 {
            (2_usize).wrapping_mul(n)
        } else {
            2_usize
        };
        let mut p: *mut Tr = my_vec_Tr_::raw_(k);
        let mut q: *mut Tr = p;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            {
                let mut i: *mut Tr = (*this).b;
                'loop_: while (i) != ((*this).e) {
                    'for_body: {
                        {
                            let __p: *mut Tr = (q as *mut ::libc::c_void).cast();
                            Tr::constructor_2(__p, LvalueRef::bind(&(*i)));
                            __p
                        };
                    }
                    {
                        i.prefix_inc();
                        q.prefix_inc()
                    };
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (q) != (p) {
                    <Tr as Destructible>::destroy(LvalueRef::bind(&raw mut (*(*q.prefix_dec()))));
                }
                c_free(p as *mut ::libc::c_void);
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        my_vec_Tr_::clear(LvalueRef::bind(this));
        c_free((*this).b as *mut ::libc::c_void);
        (*this).b = p;
        (*this).e = q;
        (*this).c = p.offset((k) as isize);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<my_vec_Tr_>>) {
        let o = o.as_ptr() as *const my_vec_Tr_;
        (&raw mut (*this).b).write(std::ptr::null_mut());
        (&raw mut (*this).e).write(std::ptr::null_mut());
        (&raw mut (*this).c).write(std::ptr::null_mut());
        (*this).b = {
            (*this).e = my_vec_Tr_::raw_(my_vec_Tr_::size(LvalueRef::bind(&raw const (*o))));
            (*this).e
        };
        (*this).c = (*this)
            .b
            .offset((my_vec_Tr_::size(LvalueRef::bind(&raw const (*o)))) as isize);
        {
            let mut __begin0: *const Tr = my_vec_Tr_::begin_17(LvalueRef::bind(&raw const (*o)));
            let mut __end0: *const Tr = my_vec_Tr_::end_18(LvalueRef::bind(&raw const (*o)));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let x: *const Tr = &(*__begin0);
                {
                    let __p: *mut Tr = ((*this).e.postfix_inc() as *mut ::libc::c_void).cast();
                    Tr::constructor_2(__p, LvalueRef::bind(x));
                    __p
                };
            }
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<my_vec_Tr_>) {
        let o = o.as_ptr() as *mut my_vec_Tr_;
        (&raw mut (*this).b).write({
            temporary!(__tmp_0: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = std::ptr::null_mut());
                exchange_4(LvalueRef::bind(&mut (*o).b), RvalueRef::bind(&mut __tmp_0))
            }
        });
        (&raw mut (*this).e).write({
            temporary!(__tmp_1: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1 = std::ptr::null_mut());
                exchange_4(LvalueRef::bind(&mut (*o).e), RvalueRef::bind(&mut __tmp_1))
            }
        });
        (&raw mut (*this).c).write({
            temporary!(__tmp_2: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_2 = std::ptr::null_mut());
                exchange_4(LvalueRef::bind(&mut (*o).c), RvalueRef::bind(&mut __tmp_2))
            }
        });
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<my_vec_Tr_>,
    ) -> LvalueRef<my_vec_Tr_> {
        let o = o.as_ptr() as *mut my_vec_Tr_;
        let this = this.as_ptr() as *mut my_vec_Tr_;
        my_vec_Tr_::swap(LvalueRef::bind(this), LvalueRef::bind(o));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, o: LvalueRef<my_vec_Tr_>) {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        let o = o.as_ptr() as *mut my_vec_Tr_;
        swap((&mut (*this).b).bind_lvalue(), (&mut (*o).b).bind_lvalue());
        swap((&mut (*this).e).bind_lvalue(), (&mut (*o).e).bind_lvalue());
        swap((&mut (*this).c).bind_lvalue(), (&mut (*o).c).bind_lvalue());
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        'loop_: while ((*this).e) != ((*this).b) {
            <Tr as Destructible>::destroy(LvalueRef::bind(&raw mut (*(*(*this).e.prefix_dec()))));
        }
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const my_vec_Tr_;
        return ((((*this).e as usize)
            .wrapping_sub((*this).b as usize)
            .cast_signed()
            / ::std::mem::size_of::<Tr>().cast_signed()) as i64) as usize;
    }
    pub unsafe fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Tr> {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        return LvalueRef::bind(&mut (*(*this).b.offset((i) as isize)));
    }
    pub unsafe fn begin_15(this: LvalueRef<Self>) -> *mut Tr {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        return (*this).b;
    }
    pub unsafe fn begin_17(this: LvalueRef<Const<Self>>) -> *const Tr {
        let this = this.as_ptr() as *const my_vec_Tr_;
        return ((*this).b).cast_const();
    }
    pub unsafe fn end_18(this: LvalueRef<Const<Self>>) -> *const Tr {
        let this = this.as_ptr() as *const my_vec_Tr_;
        return ((*this).e).cast_const();
    }
    pub unsafe fn erase(this: LvalueRef<Self>, mut i: *mut Tr) -> *mut Tr {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        {
            let mut j: *mut Tr = i.offset((1) as isize);
            'loop_: while (j) != ((*this).e) {
                'for_body: {
                    {
                        let _arg0: *const Tr = &(*j);
                        assign!((*j.offset((-1_i32) as isize)) = *_arg0)
                    };
                }
                j.prefix_inc();
            }
        }
        <Tr as Destructible>::destroy(LvalueRef::bind(&raw mut (*(*(*this).e.prefix_dec()))));
        return i;
    }
    pub unsafe fn emplace_back_11_int_ref(
        this: LvalueRef<Self>,
        a: LvalueRef<i32>,
    ) -> LvalueRef<Tr> {
        let this = this.as_ptr() as *mut my_vec_Tr_;
        let a = a.as_ptr() as *mut i32;
        if ((*this).e) == ((*this).c) {
            my_vec_Tr_::grow(LvalueRef::bind(this));
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Tr = ((*this).e.postfix_inc() as *mut ::libc::c_void).cast();
                Tr::constructor_1(__p, *a);
                __p
            }),
        );
    }
}
impl Destructible for my_vec_Tr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut my_vec_Tr_;
        my_vec_Tr_::clear(LvalueRef::bind(this));
        c_free((*this).b as *mut ::libc::c_void);
    }
}
impl CopyAssignable for my_vec_Tr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            my_vec_Tr_::constructor_3(LvalueRef::bind(src.as_ptr() as *const my_vec_Tr_))
        );
        my_vec_Tr_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for my_vec_Tr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            my_vec_Tr_::constructor_4(RvalueRef::bind(src.as_ptr() as *mut my_vec_Tr_))
        );
        my_vec_Tr_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl Default for my_vec_Tr_ {
    fn default() -> Self {
        unsafe {
            my_vec_Tr_ {
                b: std::ptr::null_mut(),
                e: std::ptr::null_mut(),
                c: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct my_vec_std_basic_string_char__ {
    b: *mut Vec<libc::c_char>,
    e: *mut Vec<libc::c_char>,
    c: *mut Vec<libc::c_char>,
}
impl my_vec_std_basic_string_char__ {
    unsafe fn raw_(mut n: usize) -> *mut Vec<libc::c_char> {
        return throwing_operator_New_3(
            (n as u64).wrapping_mul(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize,
        ) as *mut Vec<libc::c_char>;
    }
    unsafe fn grow(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        let mut n: usize =
            my_vec_std_basic_string_char__::size(LvalueRef::bind((this).cast_const()));
        let mut k: usize = if n != 0 {
            (2_usize).wrapping_mul(n)
        } else {
            2_usize
        };
        let mut p: *mut Vec<libc::c_char> = my_vec_std_basic_string_char__::raw_(k);
        let mut q: *mut Vec<libc::c_char> = p;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            {
                let mut i: *mut Vec<libc::c_char> = (*this).b;
                'loop_: while (i) != ((*this).e) {
                    'for_body: {
                        {
                            let __p: *mut Vec<libc::c_char> = (q as *mut ::libc::c_void).cast();
                            (__p).write(std::mem::replace(&mut (*i), vec![0]));
                            __p
                        };
                    }
                    {
                        i.prefix_inc();
                        q.prefix_inc()
                    };
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while (q) != (p) {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(*q.prefix_dec()));
                }
                c_free(p as *mut ::libc::c_void);
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        my_vec_std_basic_string_char__::clear(LvalueRef::bind(this));
        c_free((*this).b as *mut ::libc::c_void);
        (*this).b = p;
        (*this).e = q;
        (*this).c = p.offset((k) as isize);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        l: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
    ) {
        let l = l.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
        (&raw mut (*this).b).write(std::ptr::null_mut());
        (&raw mut (*this).e).write(std::ptr::null_mut());
        (&raw mut (*this).c).write(std::ptr::null_mut());
        {
            let mut __begin0: *const Vec<libc::c_char> = (*l).begin();
            let mut __end0: *const Vec<libc::c_char> = (*l).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let x: *const Vec<libc::c_char> = &(*__begin0);
                my_vec_std_basic_string_char__::push_back(
                    LvalueRef::bind(this),
                    LvalueRef::bind(x),
                );
            }
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        'loop_: while ((*this).e) != ((*this).b) {
            Destructible::destroy(ReferenceBinding::bind_lvalue(*(*this).e.prefix_dec()));
        }
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, x: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        let x = x.as_ptr() as *const Vec<libc::c_char>;
        if ((*this).e) == ((*this).c) {
            let mut t: Vec<libc::c_char> = (*x).clone();
            let _dtor_t = DestroyGuard::new(&raw mut t);
            my_vec_std_basic_string_char__::emplace_back_11_class_std_basic_string_char_(
                LvalueRef::bind(this),
                RvalueRef::bind(&mut t),
            );
        } else {
            my_vec_std_basic_string_char__::emplace_back_11_const_class_std_basic_string_char__ref(
                LvalueRef::bind(this),
                LvalueRef::bind(x),
            );
        }
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const my_vec_std_basic_string_char__;
        return ((((*this).e as usize)
            .wrapping_sub((*this).b as usize)
            .cast_signed()
            / ::std::mem::size_of::<Vec<libc::c_char>>().cast_signed()) as i64)
            as usize;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        return LvalueRef::bind(&mut (*(*this).b.offset((i) as isize)));
    }
    pub unsafe fn begin_15(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        return (*this).b;
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        return (*this).e;
    }
    pub unsafe fn emplace_back_11_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        a: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        if ((*this).e) == ((*this).c) {
            my_vec_std_basic_string_char__::grow(LvalueRef::bind(this));
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).e.postfix_inc() as *mut ::libc::c_void).cast();
                (__p).write(std::mem::replace(&mut (*a), vec![0]));
                __p
            }),
        );
    }
    pub unsafe fn emplace_back_11_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        if ((*this).e) == ((*this).c) {
            my_vec_std_basic_string_char__::grow(LvalueRef::bind(this));
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).e.postfix_inc() as *mut ::libc::c_void).cast();
                (__p).write((*a).clone());
                __p
            }),
        );
    }
}
impl Destructible for my_vec_std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut my_vec_std_basic_string_char__;
        my_vec_std_basic_string_char__::clear(LvalueRef::bind(this));
        c_free((*this).b as *mut ::libc::c_void);
    }
}
impl Default for my_vec_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            my_vec_std_basic_string_char__ {
                b: std::ptr::null_mut(),
                e: std::ptr::null_mut(),
                c: std::ptr::null_mut(),
            }
        }
    }
}
impl my_fn_int__int__ {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).buf).write([0_u8; 24]);
        (&raw mut (*this).vt).write(
            my_fn_int__int__::table_2_class__lambda_at_handwritten_library_classes_cpp_295_24_(),
        );
        {
            {
                let __p: *mut FnPtr<fn(i32) -> i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((*f).move_from());
                __p
            };
        }
    }
}
impl my_fn_int__int__ {
    pub unsafe fn constructor_2_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).buf).write([0_u8; 24]);
        (&raw mut (*this).vt).write(
            my_fn_int__int__::table_2_class__lambda_at_handwritten_library_classes_cpp_297_7_(),
        );
        {
            {
                let __p: *mut *mut FnPtr<fn(i32) -> i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(Box::leak(Box::new((*f).move_from())) as *mut FnPtr<fn(i32) -> i32>);
                __p
            };
        }
    }
}
static mut N_5: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (3_usize).wrapping_mul(::std::mem::size_of::<*mut ::libc::c_void>() as usize)
});
static mut small_6: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<FnPtr<fn(i32) -> i32>>())
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut N_5))
});
static mut small_7: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (::std::mem::size_of::<FnPtr<fn(i32) -> i32>>())
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut N_5))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct my_fn_int__int___VT {
    pub call: Option<unsafe fn(*mut ::libc::c_void, RvalueRef<i32>) -> i32>,
    pub copy: Option<unsafe fn(*mut ::libc::c_void, *const ::libc::c_void)>,
    pub destroy: Option<unsafe fn(*mut ::libc::c_void)>,
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct my_fn_int__int__ {
    buf: [u8; 24],
    vt: *const my_fn_int__int___VT,
}
impl my_fn_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<my_fn_int__int__>>) {
        let o = o.as_ptr() as *const my_fn_int__int__;
        (&raw mut (*this).buf).write([0_u8; 24]);
        (&raw mut (*this).vt).write((*o).vt);
        if !((*this).vt).is_null() {
            {
                let _arg0: *mut ::libc::c_void = (*this).buf.as_mut_ptr() as *mut ::libc::c_void;
                let _arg1: *const ::libc::c_void = (*o).buf.as_ptr() as *const ::libc::c_void;
                ((*(*this).vt).copy).unwrap()(_arg0, _arg1)
            };
        }
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_ptr() as *const my_fn_int__int__;
        if !(!((*this).vt).is_null()) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_logic_error =
                        Box::leak(Box::new(<std_logic_error>::zero_init()));
                    std_logic_error::constructor_2(__p, c"empty".as_ptr());
                    __p
                },
                "std::logic_error",
                [
                    ("St11logic_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        return {
            let _arg0: *mut ::libc::c_void =
                ((*this).buf.as_ptr()).cast_mut() as *mut ::libc::c_void;
            ((*(*this).vt).call).unwrap()(_arg0, RvalueRef::bind(&mut a))
        };
    }
    unsafe fn get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_(
        mut p: *mut ::libc::c_void,
    ) -> *mut FnPtr<fn(i32) -> i32> {
        {
            return p as *mut FnPtr<fn(i32) -> i32>;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_(
        mut p: *mut ::libc::c_void,
    ) -> *mut FnPtr<fn(i32) -> i32> {
        {
            return *(p as *mut *mut FnPtr<fn(i32) -> i32>);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn table_2_class__lambda_at_handwritten_library_classes_cpp_295_24_()
    -> *const my_fn_int__int___VT {
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut t_8))
            as *const my_fn_int__int___VT;
    }
    unsafe fn table_2_class__lambda_at_handwritten_library_classes_cpp_297_7_()
    -> *const my_fn_int__int___VT {
        return &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut t_9))
            as *const my_fn_int__int___VT;
    }
}
impl CopyAssignable for my_fn_int__int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<my_fn_int__int__>>,
    ) -> LvalueRef<my_fn_int__int__> {
        let this = this.as_ptr() as *mut my_fn_int__int__;
        let o = o.as_ptr() as *const my_fn_int__int__;
        if ((this).cast_const()) != (o) {
            <my_fn_int__int__ as Destructible>::destroy(LvalueRef::bind(this));
            {
                let __p: *mut my_fn_int__int__ = (this as *mut ::libc::c_void).cast();
                my_fn_int__int__::constructor_3(__p, LvalueRef::bind(o));
                __p
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for my_fn_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut my_fn_int__int__;
        if !((*this).vt).is_null() {
            {
                let _arg0: *mut ::libc::c_void = (*this).buf.as_mut_ptr() as *mut ::libc::c_void;
                ((*(*this).vt).destroy).unwrap()(_arg0)
            };
        }
    }
}
impl Default for my_fn_int__int__ {
    fn default() -> Self {
        unsafe {
            my_fn_int__int__ {
                buf: [0_u8; 24],
                vt: std::ptr::null(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct my_CB {
    pub __vptr: VPtr<my_CB_VTable>,
    pub n: i64,
}
pub struct my_CB_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut my_CB, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut my_CB),
    pub __destroy: unsafe fn(*mut my_CB),
    pub kill: unsafe fn(LvalueRef<my_CB>),
}
impl my_CB {
    const __VTABLE_0: my_CB_VTable = my_CB_VTable {
        __type: TypeInfo::of::<my_CB>(c"N2my2CBE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        kill: |__this| pure_virtual_call(),
    };
    pub unsafe fn kill_virtual(this: LvalueRef<my_CB>) {
        let __f = (*(this.as_ptr() as *mut my_CB)).__vptr.get().kill;
        __f(this)
    }
}
impl my_CB {
    unsafe fn delete_virtual(__p: *mut my_CB) {
        let __p = __p as *mut my_CB;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl my_CB {
    unsafe fn destroy_virtual(this: LvalueRef<my_CB>) {
        let __p = this.as_ptr() as *mut my_CB;
        let __p = __p as *mut my_CB;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl my_CB {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&my_CB::__VTABLE_0));
        (&raw mut (*this).n).write(1_i64);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<my_CB>>) {
        let _a0 = _a0.as_ptr() as *const my_CB;
        (&raw mut (*this).__vptr).write(VPtr::new(&my_CB::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
impl Destructible for my_CB {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_CB;
        (&raw mut (*this).__vptr).write(VPtr::new(&my_CB::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl my_rc_Sq_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut q: *mut Sq) {
        (&raw mut (*this).p).write(q);
        (&raw mut (*this).cb).write(base_ptr!(
            {
                let __p: *mut my_rc_Sq__P_Sq_ = Box::leak(Box::new(<my_rc_Sq__P_Sq_>::zero_init()));
                my_rc_Sq__P_Sq_::constructor_1(__p, q);
                __p
            },
            __base
        ) as *mut my_CB);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct my_rc_Sq__P_Sq_ {
    pub __base: my_CB,
    pub p: *mut Sq,
}
impl my_rc_Sq__P_Sq_ {
    const __VTABLE_0: my_CB_VTable = my_CB_VTable {
        __type: TypeInfo::of::<my_rc_Sq__P_Sq_>(c"N2my2rcI2SqE1PIS1_EE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, my_rc_Sq__P_Sq_, __base) as *mut my_rc_Sq__P_Sq_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<my_rc_Sq__P_Sq_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, my_rc_Sq__P_Sq_, __base) as *mut my_rc_Sq__P_Sq_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, my_rc_Sq__P_Sq_, __base) as *mut my_rc_Sq__P_Sq_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        kill: |__this| unsafe {
            my_rc_Sq__P_Sq_::kill(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut my_CB,
                my_rc_Sq__P_Sq_,
                __base
            ) as *mut my_rc_Sq__P_Sq_))
        },
    };
    pub unsafe fn kill_virtual(this: LvalueRef<my_rc_Sq__P_Sq_>) {
        my_CB::kill_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut my_rc_Sq__P_Sq_, __base) as *mut my_CB,
        ))
    }
}
impl my_rc_Sq__P_Sq_ {
    unsafe fn delete_virtual(__p: *mut my_rc_Sq__P_Sq_) {
        let __p = base_ptr!(__p, __base) as *mut my_CB;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl my_rc_Sq__P_Sq_ {
    unsafe fn destroy_virtual(this: LvalueRef<my_rc_Sq__P_Sq_>) {
        let __p = this.as_ptr() as *mut my_rc_Sq__P_Sq_;
        let __p = base_ptr!(__p, __base) as *mut my_CB;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl my_rc_Sq__P_Sq_ {
    pub unsafe fn constructor_1(this: *mut Self, mut q: *mut Sq) {
        my_CB::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        (&raw mut (*this).p).write(q);
    }
    pub unsafe fn kill(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut my_rc_Sq__P_Sq_;
        {
            let __p = (*this).p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Shape;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<my_rc_Sq__P_Sq_>>) {
        let _a0 = _a0.as_ptr() as *const my_rc_Sq__P_Sq_;
        my_CB::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        (&raw mut (*this).p).write((*_a0).p);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<my_rc_Sq__P_Sq_>) {
        let _a0 = _a0.as_ptr() as *mut my_rc_Sq__P_Sq_;
        my_CB::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        (&raw mut (*this).p).write((*_a0).p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct my_rc_Sq_ {
    p: *mut Sq,
    cb: *mut my_CB,
}
impl my_rc_Sq_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn use_(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const my_rc_Sq_;
        return if !((*this).cb).is_null() {
            (*(*this).cb).n
        } else {
            0_i64
        };
    }
}
impl Destructible for my_rc_Sq_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut my_rc_Sq_;
        if (!((*this).cb).is_null()) && (!((*(*(*this).cb).n.prefix_dec()) != 0)) {
            my_CB::kill_virtual(LvalueRef::bind(&raw mut (*(*this).cb)));
            {
                let __p = (*this).cb;
                if !__p.is_null() {
                    let __p = __p as *mut my_CB;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for my_rc_Sq_ {
    fn default() -> Self {
        unsafe {
            my_rc_Sq_ {
                p: std::ptr::null_mut(),
                cb: std::ptr::null_mut(),
            }
        }
    }
}
impl my_rc_Shape_ {
    pub unsafe fn constructor_4_1(this: *mut Self, o: LvalueRef<Const<my_rc_Sq_>>) {
        let o = o.as_ptr() as *const my_rc_Sq_;
        (&raw mut (*this).p).write(base_ptr!((*o).p, __base) as *mut Shape);
        (&raw mut (*this).cb).write((*o).cb);
        if !((*this).cb).is_null() {
            (*(*this).cb).n.prefix_inc();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct my_rc_Shape_ {
    p: *mut Shape,
    cb: *mut my_CB,
}
impl my_rc_Shape_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<my_rc_Shape_>>) {
        let o = o.as_ptr() as *const my_rc_Shape_;
        (&raw mut (*this).p).write((*o).p);
        (&raw mut (*this).cb).write((*o).cb);
        if !((*this).cb).is_null() {
            (*(*this).cb).n.prefix_inc();
        }
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<my_rc_Shape_>,
    ) -> LvalueRef<my_rc_Shape_> {
        let o = o.as_ptr() as *mut my_rc_Shape_;
        let this = this.as_ptr() as *mut my_rc_Shape_;
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        swap(
            (&mut (*this).cb).bind_lvalue(),
            (&mut (*o).cb).bind_lvalue(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Shape {
        let this = this.as_ptr() as *const my_rc_Shape_;
        return (*this).p;
    }
}
impl Destructible for my_rc_Shape_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut my_rc_Shape_;
        if (!((*this).cb).is_null()) && (!((*(*(*this).cb).n.prefix_dec()) != 0)) {
            my_CB::kill_virtual(LvalueRef::bind(&raw mut (*(*this).cb)));
            {
                let __p = (*this).cb;
                if !__p.is_null() {
                    let __p = __p as *mut my_CB;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl CopyAssignable for my_rc_Shape_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            my_rc_Shape_::constructor_3(LvalueRef::bind(src.as_ptr() as *const my_rc_Shape_))
        );
        my_rc_Shape_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for my_rc_Shape_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            my_rc_Shape_::constructor_3(LvalueRef::bind(src.as_ptr() as *mut my_rc_Shape_))
        );
        my_rc_Shape_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl Default for my_rc_Shape_ {
    fn default() -> Self {
        unsafe {
            my_rc_Shape_ {
                p: std::ptr::null_mut(),
                cb: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct my_leaf_0__int_ {
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct my_leaf_1__std_basic_string_char__ {
    pub v: Vec<libc::c_char>,
}
impl my_leaf_1__std_basic_string_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<my_leaf_1__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut my_leaf_1__std_basic_string_char__;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct my_leaf_2__double_ {
    pub v: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_
{
    pub __base: my_leaf_0__int_,
    pub __base_1: my_leaf_1__std_basic_string_char__,
    pub __base_2: my_leaf_2__double_,
}
impl my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut t_0: i32,
        t_1: ParameterObject<Vec<libc::c_char>>,
        mut t_2: f64,
    ) {
        let t_1 = t_1.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__base).write(my_leaf_0__int_ { v: t_0 });
        (&raw mut (*this).__base_1).write(my_leaf_1__std_basic_string_char__ {
            v: std::mem::replace(&mut (*t_1), vec![0]),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base_2).write(my_leaf_2__double_ { v: t_2 });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        my_leaf_1__std_basic_string_char__::constructor_3(
            &raw mut (*this).__base_1,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base_2).write((*_a0).__base_2);
    }
    pub unsafe fn apply_2_class__lambda_at_handwritten_library_classes_cpp_319_11_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) {
        let this =  this.as_ptr() as *mut my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_  ;
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        {
            let _x_0: *mut i32 = &mut (*this).__base.v;
            let _x_1: *mut Vec<libc::c_char> = &mut (*this).__base_1.v;
            let _x_2: *mut f64 = &mut (*this).__base_2.v;
            (*f).spec::<fn(LvalueRef<i32>, LvalueRef<Vec<libc::c_char>>, LvalueRef<f64>)>(0)
                .call(
                    LvalueRef::bind(_x_0),
                    LvalueRef::bind(_x_1),
                    LvalueRef::bind(_x_2),
                )
        };
        return;
    }
}
pub unsafe fn get_10(
    l: LvalueRef<my_leaf_1__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let l = l.as_ptr() as *mut my_leaf_1__std_basic_string_char__;
    return LvalueRef::bind(&mut (*l).v);
}
pub unsafe fn get_11(l: LvalueRef<my_leaf_2__double_>) -> LvalueRef<f64> {
    let l = l.as_ptr() as *mut my_leaf_2__double_;
    return LvalueRef::bind(&mut (*l).v);
}
static mut t_8: std::cell::LazyCell<my_fn_int__int___VT> = std::cell::LazyCell::new(|| unsafe {
    my_fn_int__int___VT {
        call: Some(|mut p: *mut ::libc::c_void, a: RvalueRef<i32>| -> i32 {
            unsafe {
                let a = a.as_ptr() as *mut i32;
                return (   * my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_ ( p , )   ) .call (   * a   , ) ;
            }
        }),
        copy: Some(
            |mut d: *mut ::libc::c_void, mut s: *const ::libc::c_void| unsafe {
                {
                    {
                        let __p: *mut FnPtr<fn(i32) -> i32> = (d).cast();
                        (__p).write(( * my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_ ( ( s ) .cast_mut() , ) ) .copy_from() ) ;
                        __p
                    };
                }
            },
        ),
        destroy: Some(|mut p: *mut ::libc::c_void| unsafe {
            {
                _ = my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_ ( p , ) ;
            }
        }),
    }
});
static mut t_9: std::cell::LazyCell<my_fn_int__int___VT> = std::cell::LazyCell::new(|| unsafe {
    my_fn_int__int___VT {
        call: Some(|mut p: *mut ::libc::c_void, a: RvalueRef<i32>| -> i32 {
            unsafe {
                let a = a.as_ptr() as *mut i32;
                return (   * my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_ ( p , )   ) .call (   * a   , ) ;
            }
        }),
        copy: Some(
            |mut d: *mut ::libc::c_void, mut s: *const ::libc::c_void| unsafe {
                {
                    {
                        let __p: *mut *mut FnPtr<fn(i32) -> i32> = (d).cast();
                        (__p).write( Box::leak(Box::new(( * my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_ ( ( s ) .cast_mut() , ) ) .copy_from() )) as *mut FnPtr<fn(i32 ,) -> i32 >   ) ;
                        __p
                    };
                }
            },
        ),
        destroy: Some(|mut p: *mut ::libc::c_void| unsafe {
            {
                {
                    let __p = my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_ ( p , ) ;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }),
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tr {
    pub id: i32,
}
impl Tr {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_12)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tr>>) {
        let o = o.as_ptr() as *const Tr;
        (&raw mut (*this).id).write((*o).id);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut throws_13)) != 0)
            && (!((*(*std::cell::LazyCell::force_mut(&mut *&raw mut throws_13)).prefix_dec()) != 0))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(__p, c"copy".as_ptr());
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_12)).prefix_inc();
    }
}
impl Destructible for Tr {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Tr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_12)).prefix_dec();
    }
}
pub static mut live_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut throws_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> f64,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().area;
        __f(this)
    }
}
impl Shape {
    unsafe fn delete_virtual(__p: *mut Shape) {
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Shape {
    unsafe fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_ptr() as *mut Shape;
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.as_ptr() as *const Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        libc::printf(c"~Shape ".as_ptr() as *const libc::c_char);
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Sq {
    pub __base: Shape,
    pub s: f64,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Sq::area(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const Shape, Sq, __base) as *const Sq,
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Sq, __base) as *const Shape,
        ))
    }
}
impl Sq {
    unsafe fn delete_virtual(__p: *mut Sq) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Sq {
    unsafe fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_ptr() as *mut Sq;
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub unsafe fn constructor_1(this: *mut Self, mut x: f64) {
        Shape::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write(x);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const Sq;
        return ((*this).s) * ((*this).s);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.as_ptr() as *const Sq;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
}
impl Destructible for Sq {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Sq;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        libc::printf(c"~Sq ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn vsum_14(mut f: *const libc::c_char, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut s: i32 = 0;
    'loop_: while (*f) != 0 {
        'for_body: {
            s += if ((*f) as i32) == (('d' as libc::c_char) as i32) {
                ap.arg::<i32>()
            } else {
                if ((*f) as i32) == (('f' as libc::c_char) as i32) {
                    ap.arg::<f64>() as i32
                } else {
                    (libc::strlen(ap.arg::<*const libc::c_char>())) as i32
                }
            };
        }
        f.prefix_inc();
    }
    return s;
}
pub static mut hits_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut jb_16: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: my_vec_std_basic_string_char__ = <my_vec_std_basic_string_char__>::default();
    let mut _dtor_s = None;
    let mut k: i32 = 0_i32;
    let mut f: my_fn_int__int__ = <my_fn_int__int__>::default();
    let mut _dtor_f = None;
    let mut g: my_fn_int__int__ = <my_fn_int__int__>::default();
    let mut _dtor_g = None;
    let mut big: Vec<libc::c_char> = vec![0];
    let mut _dtor_big = None;
    let mut h: my_fn_int__int__ = <my_fn_int__int__>::default();
    let mut _dtor_h = None;
    let mut t_0 : my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ = unsafe { <my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ >::zero_init() } ;
    let mut _dtor_t_0 = None;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| unsafe { goto_block! ( { '__entry: { if __jumps.enters(0) { goto!('__setjmp_1); } { let mut v : my_vec_Tr_ = <my_vec_Tr_ >::default() ;
;
let _dtor_v = DestroyGuard::new(&raw mut v) ;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while   ( i ) < ( 5 )   { 'for_body: { my_vec_Tr_::emplace_back_11_int_ref ( LvalueRef::bind(&raw mut v ) , LvalueRef ::bind ( & mut i ) , ) ;
} i .prefix_inc() ;
} } object!(w, my_vec_Tr_::constructor_3(LvalueRef::bind(& v ))); ;
;
  { let __object = &raw mut w ; let _i: *mut Tr  = my_vec_Tr_::begin_15 ( LvalueRef::bind(&raw mut w ) , ) . offset ( ( 1 ) as isize ) ; my_vec_Tr_::erase ( LvalueRef::bind(__object) , _i , ) }   ;
libc:: printf ( c"%zu %zu %d %d\n" .as_ptr() as *const libc::c_char ,   my_vec_Tr_::size ( LvalueRef::bind(&raw const v ) , )   ,   my_vec_Tr_::size ( LvalueRef::bind(&raw const w ) , )   ,   ( * ((my_vec_Tr_ :: operator_index ( LvalueRef::bind(&raw mut w ) , 1_usize , ) ).as_ptr() as *mut Tr ) ) . id   ,    *std::cell::LazyCell::force_mut(&mut *&raw mut live_12)    , ) ;
(*std::cell::LazyCell::force_mut(&mut *&raw mut throws_13)) = 3 ;
match ::libcc2rs::catch::<()>(&["St9exception", ], || unsafe { object!(x, my_vec_Tr_::constructor_3(LvalueRef::bind(& v ))); ;
;
libc:: printf ( c"no\n" .as_ptr() as *const libc::c_char , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<*mut std_exception >("St9exception") { let e : *mut std_exception = __thrown ;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   std_exception::what_virtual ( LvalueRef::bind(&raw const ( * e ) ) , )   , ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
(*std::cell::LazyCell::force_mut(&mut *&raw mut throws_13)) = 0 ;
{ temporary!(__tmp_3: my_vec_Tr_ = ZeroInitialization::zero_init());  { temporary!(__tmp_3, my_vec_Tr_::constructor_4(&raw mut __tmp_3, RvalueRef::bind(& mut w )) ); my_vec_Tr_ :: copy_assign ( LvalueRef::bind(&raw mut v ) , ParameterObject::bind(& mut __tmp_3) , ) }   } ;
libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   my_vec_Tr_::size ( LvalueRef::bind(&raw const v ) , )   , ) ;
} s = { temporary!(__tmp_5: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_4: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());{ let mut __v: my_vec_std_basic_string_char__  = ZeroInitialization::zero_init(); my_vec_std_basic_string_char__::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_4 = CxxInitializerList::new(  temporary!(__tmp_5 = [ std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"bb" .as_ptr()  , (0..).take_while(|&i| *(c"bb" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"ccc" .as_ptr()  , (0..).take_while(|&i| *(c"ccc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 3) )) ) ;
__v } } ;
;
_dtor_s = Some(DestroyGuard::new(&raw mut s)) ;
;
  { let __object = &raw mut s ; let _x: *const Vec<libc::c_char>  = & ( * ((my_vec_std_basic_string_char__ :: operator_index ( LvalueRef::bind(&raw mut s ) , 2_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ; my_vec_std_basic_string_char__::push_back ( LvalueRef::bind(__object) , LvalueRef ::bind ( _x ) , ) }   ;
  { let __object = &raw mut s ; let _x: *const Vec<libc::c_char>  = & ( * ((my_vec_std_basic_string_char__ :: operator_index ( LvalueRef::bind(&raw mut s ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ; my_vec_std_basic_string_char__::push_back ( LvalueRef::bind(__object) , LvalueRef ::bind ( _x ) , ) }   ;
{ ;
let mut __begin1 : *mut Vec<libc::c_char> = my_vec_std_basic_string_char__::begin_15 ( LvalueRef::bind(&raw mut s ) , ) ;
;
;
let mut __end1 : *mut Vec<libc::c_char> = my_vec_std_basic_string_char__::end_16 ( LvalueRef::bind(&raw mut s ) , ) ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let x : *mut Vec<libc::c_char> = & mut ( * __begin1 ) ;
;
;
libc:: printf ( c"%s," .as_ptr() as *const libc::c_char ,   (  * x   ).as_ptr()   , ) ;
} } libc::puts( c"" .as_ptr()  ) ;
k = 5 ;
;
;
f = { temporary!(__tmp_6: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());{ let mut __v: my_fn_int__int__  = ZeroInitialization::zero_init(); my_fn_int__int__::constructor_2_1(&raw mut __v, RvalueRef::bind(temporary!(__tmp_6 = lambda! ( { let k : *mut i32 = & mut k ;
} , | mut x : i32 , | -> i32 { return   ( x ) + (   * k   )   ;
} ) ) )) ;
__v } } ;
;
_dtor_f = Some(DestroyGuard::new(&raw mut f)) ;
g = <my_fn_int__int__ >::default() ;
;
_dtor_g = Some(DestroyGuard::new(&raw mut g)) ;
;
big = vec![   'z' as libc::c_char    ; ( 50_usize  ) as usize].iter().cloned().chain(std::iter::once(0)).collect::<Vec<_>>() ;
;
_dtor_big = Some(DestroyGuard::new(&raw mut big)) ;
;
{ temporary!(__tmp_8: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());temporary!(__tmp_7: my_fn_int__int__ = ZeroInitialization::zero_init());  { temporary!(__tmp_7, my_fn_int__int__::constructor_2_2(&raw mut __tmp_7, RvalueRef::bind(temporary!(__tmp_8 = lambda! ( { #[guarded] let big : Vec<libc::c_char> = (big ).clone() ;
let k : i32 = k ;
let t : Vec<libc::c_char> = std::slice::from_raw_parts( c"t" .as_ptr()  , (0..).take_while(|&i| *(c"t" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ;
} , | mut x : i32 , | -> i32 { return   (   (   (   (  (big ).len() - 1  ) as i32   ) + ( k )   ) + ( x )   ) + (   (  (t ).len() - 1  ) as i32   )   ;
} ) ) )) ); assign!(g  = __tmp_7) }   } ;
h = { let mut __v: my_fn_int__int__  = ZeroInitialization::zero_init(); my_fn_int__int__::constructor_3(&raw mut __v, LvalueRef::bind(& g )) ;
__v } ;
;
_dtor_h = Some(DestroyGuard::new(&raw mut h)) ;
;
assign!(g  = f ) ;
k = 6 ;
libc:: printf ( c"%d %d %d\n" .as_ptr() as *const libc::c_char ,   my_fn_int__int__ :: operator_call ( LvalueRef::bind(&raw const f ) , 1 , )   ,   my_fn_int__int__ :: operator_call ( LvalueRef::bind(&raw const g ) , 2 , )   ,   my_fn_int__int__ :: operator_call ( LvalueRef::bind(&raw const h ) , 3 , )   , ) ;
{ temporary!(__tmp_9: my_fn_int__int__ = ZeroInitialization::zero_init());  { temporary!(__tmp_9 = <my_fn_int__int__ >::default() ); assign!(g  = __tmp_9) }   } ;
match ::libcc2rs::catch::<()>(&["St9exception", ], || unsafe { my_fn_int__int__ :: operator_call ( LvalueRef::bind(&raw const g ) , 1 , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<*mut std_exception >("St9exception") { let e : *mut std_exception = __thrown ;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   std_exception::what_virtual ( LvalueRef::bind(&raw const ( * e ) ) , )   , ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
{ object!(a, my_rc_Sq_::constructor_2_1({ let __p: *mut Sq  = Box::leak(Box::new(<Sq >::zero_init())); Sq::constructor_1(__p, 3_f64 ) ;
__p } )); ;
;
object!(b, my_rc_Shape_::constructor_4_1(LvalueRef::bind(& a ))); ;
let mut c : my_rc_Shape_ = <my_rc_Shape_ >::default() ;
;
let _dtor_c = DestroyGuard::new(&raw mut c) ;
;
{ temporary!(__tmp_10: my_rc_Shape_ = ZeroInitialization::zero_init());  { temporary!(__tmp_10, my_rc_Shape_::constructor_3(&raw mut __tmp_10, LvalueRef::bind(& b )) ); my_rc_Shape_ :: copy_assign ( LvalueRef::bind(&raw mut c ) , ParameterObject::bind(& mut __tmp_10) , ) }   } ;
libc:: printf ( c"%ld %.1f " .as_ptr() as *const libc::c_char ,   my_rc_Sq_::use_ ( LvalueRef::bind(&raw const a ) , )   ,   Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( my_rc_Shape_ :: operator_arrow ( LvalueRef::bind(&raw const c ) , ) ) .cast_const() ) ) , )   , ) ;
} libc::puts( c"" .as_ptr()  ) ;
t_0 = { temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());{ let mut __v: my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_  = ZeroInitialization::zero_init(); my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_::constructor_1(&raw mut __v, 1 , ParameterObject::bind(temporary!(__tmp_11 = std::slice::from_raw_parts( c"x" .as_ptr()  , (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )) , 2.5_f64 ) ;
__v } } ;
;
_dtor_t_0 = Some(DestroyGuard::new(&raw mut t_0)) ;
;
match ( ((get_10 ( LvalueRef ::bind ( & mut t_0 . __base_1 ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_12,) => { {let __s = ::std::slice::from_raw_parts( c"y" .as_ptr()  , libc::strlen( c"y" .as_ptr()  )).to_vec(); (  * __tmp_12   ).append_chars(&__s);} } } ;
{ temporary!(__tmp_13: FnPtr<Generic> = ZeroInitialization::zero_init());  { let __object = &raw mut t_0 ; temporary!(__tmp_13 = lambda! ( Generic , { } , | x_0: LvalueRef<i32 >, x_1: LvalueRef<Vec<libc::c_char> >, x_2: LvalueRef<f64 >, | { let x_0 =  x_0.as_ptr() as *mut i32  ; let x_1 =  x_1.as_ptr() as *mut Vec<libc::c_char>  ; let x_2 =  x_2.as_ptr() as *mut f64  ; libc:: printf ( c"%zu " .as_ptr() as *const libc::c_char ,   3   , ) ;
{ ;
{ ;
} } ;
} ) ); my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_::apply_2_class__lambda_at_handwritten_library_classes_cpp_319_11_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_13 ) , ) }   } ;
libc:: printf ( c"%s %g\n" .as_ptr() as *const libc::c_char ,   (  * ((get_10 ( LvalueRef ::bind ( & mut t_0 . __base_1 ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   ,     * ((get_11 ( LvalueRef ::bind ( & mut t_0 . __base_2 ) , ) ).as_ptr() as *mut f64 )     , ) ;
libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   vsum_14 ( c"dfs" .as_ptr() , Box::new ( [ ( 3 ) .into() , ( 4.9_f64 ) .into() , ( c"hello" .as_ptr() ) .into() , ] ) )   , ) ;
libcc2rs::set_signal_handler_unsafe( 10  ,  Some ( | mut _a0 : i32 , | { unsafe { { let __p = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_15)) ; let __a = 1 as i32 ; ::libcc2rs::volatile_update_unsafe(__p, |__v: i32 | __v.wrapping_add(__a)) ; } ;
} } )  ) ;
libcc2rs::raise_signal_unsafe( 10  ) ;
libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     ::libcc2rs::volatile_load_unsafe(& mut (*std::cell::LazyCell::force_mut(&mut *&raw mut hits_15)) ) as i32     , ) ;
} '__setjmp_1: { { let mut r : i32 = __jumps.set_unsafe(0, __cpp2rust_save_mask_0 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_16)) .as_mut_ptr() , 0 , ) ) ;
;
;
if   r != 0   { libc:: printf ( c"jmp %d\n" .as_ptr() as *const libc::c_char ,   r   , ) ;
} else { longjmp_1 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut jb_16)) .as_mut_ptr() , 3 , ) ;
} } } } ) ;
 ::libcc2rs::Flow::Next }) { None => {} Some(::libcc2rs::Flow::Next) => break, _ => unreachable!(), }
    }
    0
}
pub unsafe fn current_new_handler_17() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_18)));
}
pub unsafe fn get_new_handler_19() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_17()).as_ptr() as *mut Option<unsafe fn()>);
}
pub unsafe fn exchange_4(
    object: LvalueRef<*mut Tr>,
    value: RvalueRef<*mut ::libc::c_void>,
) -> *mut Tr {
    let object = object.as_ptr() as *mut *mut Tr;
    let value = value.as_ptr() as *mut *mut ::libc::c_void;
    let mut old: *mut Tr = *object;
    (*object) = std::ptr::null_mut();
    return old;
}
static mut handler_18: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing___throw_bad_alloc_20() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing_operator_New_3(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_19();
        if (handler).is_none() {
            throwing___throw_bad_alloc_20();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const N_5);
    std::cell::LazyCell::force(&*&raw const small_6);
    std::cell::LazyCell::force(&*&raw const small_7);
    std::cell::LazyCell::force(&*&raw const live_12);
    std::cell::LazyCell::force(&*&raw const throws_13);
    std::cell::LazyCell::force(&*&raw const hits_15);
    std::cell::LazyCell::force(&*&raw const jb_16);
}
