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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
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
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_ptr() as *mut std_out_of_range;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.as_ptr() as *const std_out_of_range;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_ptr() as *mut std_out_of_range;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct SmallVec_Str__2_ {
    buf_: [u8; 16],
    data_: *mut Str,
    size_: usize,
    cap_: usize,
}
impl SmallVec_Str__2_ {
    unsafe fn inline_(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const SmallVec_Str__2_;
        return (((*this).data_).cast_const()) == ((*this).buf_.as_ptr() as *const Str);
    }
    unsafe fn grow(this: LvalueRef<Self>, mut cap: usize) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        let mut p: *mut Str = (c_aligned_malloc(
            (cap as u64).wrapping_mul(::std::mem::size_of::<Str>() as u64) as usize,
            (::std::mem::align_of::<Str>()) as usize,
        )) as *mut Str;
        {
            let _first: *mut Str = SmallVec_Str__2_::begin_15(LvalueRef::bind(this));
            let _last: *mut Str = SmallVec_Str__2_::end_16(LvalueRef::bind(this));
            uninitialized_move_1(_first, _last, p)
        };
        {
            let _first: *mut Str = SmallVec_Str__2_::begin_15(LvalueRef::bind(this));
            let _last: *mut Str = SmallVec_Str__2_::end_16(LvalueRef::bind(this));
            destroy_2(_first, _last)
        };
        SmallVec_Str__2_::release(LvalueRef::bind(this));
        (*this).data_ = p;
        (*this).cap_ = cap;
    }
    unsafe fn release(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        if !(SmallVec_Str__2_::inline_(LvalueRef::bind((this).cast_const()))) {
            c_free((*this).data_ as *mut ::libc::c_void);
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).buf_).write([0_u8; 16]);
        (&raw mut (*this).data_).write((*this).buf_.as_mut_ptr() as *mut Str);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).cap_).write(2_u64 as usize);
    }
    pub unsafe fn constructor_2(this: *mut Self, l: ParameterObject<CxxInitializerList<Str>>) {
        let l = l.as_ptr() as *mut CxxInitializerList<Str>;
        (&raw mut (*this).buf_).write([0_u8; 16]);
        (&raw mut (*this).data_).write((*this).buf_.as_mut_ptr() as *mut Str);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).cap_).write(2_u64 as usize);
        {
            let mut __begin0: *const Str = (*l).begin();
            let mut __end0: *const Str = (*l).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let x: *const Str = &(*__begin0);
                SmallVec_Str__2_::push_back_11(LvalueRef::bind(this), LvalueRef::bind(x));
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<SmallVec_Str__2_>>) {
        let o = o.as_ptr() as *const SmallVec_Str__2_;
        (&raw mut (*this).buf_).write([0_u8; 16]);
        (&raw mut (*this).data_).write((*this).buf_.as_mut_ptr() as *mut Str);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).cap_).write(2_u64 as usize);
        {
            let mut __begin0: *const Str =
                SmallVec_Str__2_::begin_17(LvalueRef::bind(&raw const (*o)));
            let mut __end0: *const Str = SmallVec_Str__2_::end_18(LvalueRef::bind(&raw const (*o)));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let x: *const Str = &(*__begin0);
                SmallVec_Str__2_::push_back_11(LvalueRef::bind(this), LvalueRef::bind(x));
            }
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, o: RvalueRef<SmallVec_Str__2_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_ptr() as *mut SmallVec_Str__2_;
        (&raw mut (*this).buf_).write([0_u8; 16]);
        (&raw mut (*this).data_).write((*this).buf_.as_mut_ptr() as *mut Str);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).cap_).write(2_u64 as usize);
        if SmallVec_Str__2_::inline_(LvalueRef::bind(&raw const (*o))) {
            {
                let _first: *mut Str = SmallVec_Str__2_::begin_15(LvalueRef::bind(&raw mut (*o)));
                let _last: *mut Str = SmallVec_Str__2_::end_16(LvalueRef::bind(&raw mut (*o)));
                uninitialized_move_1(_first, _last, (*this).data_)
            };
            (*this).size_ = (*o).size_;
            SmallVec_Str__2_::clear(LvalueRef::bind(&raw mut (*o)));
        } else {
            {
                temporary!(__tmp_0: *mut Str = ZeroInitialization::zero_init());
                (*this).data_ = {
                    let _object: *mut *mut Str = &mut (*o).data_;
                    temporary!(__tmp_0 = (*o).buf_.as_mut_ptr() as *mut Str);
                    exchange_3(LvalueRef::bind(_object), RvalueRef::bind(&mut __tmp_0))
                }
            };
            {
                temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
                (*this).size_ = ({
                    temporary!(__tmp_1 = 0);
                    exchange_4(
                        LvalueRef::bind(&mut *(&raw mut (*o).size_).cast::<u64>()),
                        RvalueRef::bind(&mut __tmp_1),
                    )
                }) as usize
            };
            {
                temporary!(__tmp_2: u64 = ZeroInitialization::zero_init());
                (*this).cap_ = ({
                    temporary!(__tmp_2 = 2_u64);
                    exchange_5(
                        LvalueRef::bind(&mut *(&raw mut (*o).cap_).cast::<u64>()),
                        RvalueRef::bind(&mut __tmp_2),
                    )
                }) as usize
            };
        }
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<SmallVec_Str__2_>,
    ) -> LvalueRef<SmallVec_Str__2_> {
        let o = o.as_ptr() as *mut SmallVec_Str__2_;
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        <SmallVec_Str__2_ as Destructible>::destroy(LvalueRef::bind(this));
        {
            let __p: *mut SmallVec_Str__2_ = (this as *mut ::libc::c_void).cast();
            SmallVec_Str__2_::constructor_4(__p, RvalueRef::bind(o));
            __p
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back_11(this: LvalueRef<Self>, x: LvalueRef<Const<Str>>) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        let x = x.as_ptr() as *const Str;
        SmallVec_Str__2_::emplace_back_10_const_struct_Str_ref(
            LvalueRef::bind(this),
            LvalueRef::bind(x),
        );
    }
    pub unsafe fn push_back_12(this: LvalueRef<Self>, x: RvalueRef<Str>) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        let x = x.as_ptr() as *mut Str;
        SmallVec_Str__2_::emplace_back_10_struct_Str(LvalueRef::bind(this), RvalueRef::bind(x));
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        <Str as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*(*this).data_.offset((*(*this).size_.prefix_dec()) as isize)),
        ));
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        'loop_: while (*this).size_ != 0 {
            SmallVec_Str__2_::pop_back(LvalueRef::bind(this));
        }
    }
    pub unsafe fn begin_15(this: LvalueRef<Self>) -> *mut Str {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        return (*this).data_;
    }
    pub unsafe fn end_16(this: LvalueRef<Self>) -> *mut Str {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn begin_17(this: LvalueRef<Const<Self>>) -> *const Str {
        let this = this.as_ptr() as *const SmallVec_Str__2_;
        return ((*this).data_).cast_const();
    }
    pub unsafe fn end_18(this: LvalueRef<Const<Self>>) -> *const Str {
        let this = this.as_ptr() as *const SmallVec_Str__2_;
        return ((*this).data_.offset(((*this).size_) as isize)).cast_const();
    }
    pub unsafe fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Str> {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        if (i) >= ((*this).size_) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"SmallVec".as_ptr());
                    __p
                },
                "std::out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const SmallVec_Str__2_;
        return (*this).size_;
    }
    pub unsafe fn is_inline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const SmallVec_Str__2_;
        return SmallVec_Str__2_::inline_(LvalueRef::bind(this));
    }
    pub unsafe fn emplace_back_10_const_char__ref_arr3arr(
        this: LvalueRef<Self>,
        a: *const [libc::c_char; 3],
    ) -> LvalueRef<Str> {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        if ((*this).size_) == ((*this).cap_) {
            {
                let _cap: usize = ((*this).cap_).wrapping_mul(2_usize);
                SmallVec_Str__2_::grow(LvalueRef::bind(this), _cap)
            };
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Str = ((*this).data_.offset(((*this).size_.postfix_inc()) as isize)
                    as *mut ::libc::c_void)
                    .cast();
                Str::constructor_1(__p, (*a).as_ptr());
                __p
            }),
        );
    }
    pub unsafe fn emplace_back_10_const_struct_Str_ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<Str>>,
    ) -> LvalueRef<Str> {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        let a = a.as_ptr() as *const Str;
        if ((*this).size_) == ((*this).cap_) {
            {
                let _cap: usize = ((*this).cap_).wrapping_mul(2_usize);
                SmallVec_Str__2_::grow(LvalueRef::bind(this), _cap)
            };
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Str = ((*this).data_.offset(((*this).size_.postfix_inc()) as isize)
                    as *mut ::libc::c_void)
                    .cast();
                Str::constructor_2(__p, LvalueRef::bind(a));
                __p
            }),
        );
    }
    pub unsafe fn emplace_back_10_struct_Str(
        this: LvalueRef<Self>,
        a: RvalueRef<Str>,
    ) -> LvalueRef<Str> {
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        let a = a.as_ptr() as *mut Str;
        if ((*this).size_) == ((*this).cap_) {
            {
                let _cap: usize = ((*this).cap_).wrapping_mul(2_usize);
                SmallVec_Str__2_::grow(LvalueRef::bind(this), _cap)
            };
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Str = ((*this).data_.offset(((*this).size_.postfix_inc()) as isize)
                    as *mut ::libc::c_void)
                    .cast();
                Str::constructor_3(__p, RvalueRef::bind(a));
                __p
            }),
        );
    }
}
impl Destructible for SmallVec_Str__2_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut SmallVec_Str__2_;
        SmallVec_Str__2_::clear(LvalueRef::bind(this));
        SmallVec_Str__2_::release(LvalueRef::bind(this));
    }
}
impl CopyAssignable for SmallVec_Str__2_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            SmallVec_Str__2_::constructor_3(LvalueRef::bind(
                src.as_ptr() as *const SmallVec_Str__2_
            ))
        );
        SmallVec_Str__2_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for SmallVec_Str__2_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            SmallVec_Str__2_::constructor_4(RvalueRef::bind(src.as_ptr() as *mut SmallVec_Str__2_))
        );
        SmallVec_Str__2_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Hook {
    pub prev: *mut Hook,
    pub next: *mut Hook,
}
impl Hook {
    pub unsafe fn link(this: LvalueRef<Self>, mut at: *mut Hook) {
        let this = this.as_ptr() as *mut Hook;
        (*this).prev = (*at).prev;
        (*this).next = at;
        (*(*this).prev).next = match ({ this }, &mut ((*(*this).next).prev)) {
            (__tmp_3, __tmp_4) => {
                (*__tmp_4) = __tmp_3;
                (*__tmp_4).clone()
            }
        };
    }
    pub unsafe fn unlink(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Hook;
        (*(*this).prev).next = (*this).next;
        (*(*this).next).prev = (*this).prev;
        (*this).prev = {
            (*this).next = this;
            (*this).next
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).prev).write(this);
        (&raw mut (*this).next).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Job {
    pub __base: Hook,
    pub id: i32,
}
impl Job {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        Hook::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).id).write(i);
    }
}
impl Destructible for Job {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Job;
        Hook::unlink(LvalueRef::bind(&raw mut (*this).__base));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct IList_Job__It {
    pub h: *mut Hook,
}
impl IList_Job__It {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Job> {
        let this = this.as_ptr() as *const IList_Job__It;
        return LvalueRef::bind(&mut (*(derived_ptr!((*this).h, Job, __base) as *mut Job)));
    }
    pub unsafe fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<IList_Job__It> {
        let this = this.as_ptr() as *mut IList_Job__It;
        (*this).h = (*(*this).h).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_ne(this: LvalueRef<Const<Self>>, mut o: IList_Job__It) -> bool {
        let this = this.as_ptr() as *const IList_Job__It;
        return ((*this).h) != (o.h);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct IList_Job_ {
    head_: Hook,
}
impl IList_Job_ {
    pub unsafe fn push(this: LvalueRef<Self>, t: LvalueRef<Job>) {
        let this = this.as_ptr() as *mut IList_Job_;
        let t = t.as_ptr() as *mut Job;
        Hook::link(
            LvalueRef::bind(&raw mut (*t).__base),
            &mut (*this).head_ as *mut Hook,
        );
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> IList_Job__It {
        let this = this.as_ptr() as *mut IList_Job_;
        return IList_Job__It {
            h: (*this).head_.next,
        };
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> IList_Job__It {
        let this = this.as_ptr() as *mut IList_Job_;
        return IList_Job__It {
            h: (&mut (*this).head_ as *mut Hook),
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Hook::constructor_1(&raw mut (*this).head_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union Arena_Job__3__Slot {
    pub next: *mut Arena_Job__3__Slot,
    pub mem: [libc::c_char; 24],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena_Job__3_ {
    slots_: [Arena_Job__3__Slot; 3],
    free_: *mut Arena_Job__3__Slot,
    used_: i32,
}
impl Arena_Job__3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write([<Arena_Job__3__Slot>::default(); 3]);
        (&raw mut (*this).free_).write(std::ptr::null_mut());
        (&raw mut (*this).used_).write(0);
        {
            let mut __begin0: *mut Arena_Job__3__Slot = (*this).slots_.as_mut_ptr();
            let mut __end0: *mut Arena_Job__3__Slot =
                (*this).slots_.as_mut_ptr().offset((3_i64) as isize);
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let s: *mut Arena_Job__3__Slot = &mut (*__begin0);
                (*s).next = (*this).free_;
                (*this).free_ = s;
            }
        }
    }
    pub unsafe fn drop(this: LvalueRef<Self>, mut t: *mut Job) {
        let this = this.as_ptr() as *mut Arena_Job__3_;
        <Job as Destructible>::destroy(LvalueRef::bind(&raw mut (*t)));
        let mut s: *mut Arena_Job__3__Slot = t as *mut Arena_Job__3__Slot;
        (*s).next = (*this).free_;
        (*this).free_ = s;
        (*this).used_.prefix_dec();
    }
    pub unsafe fn used(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Arena_Job__3_;
        return (*this).used_;
    }
    pub unsafe fn make_2_int_ref(this: LvalueRef<Self>, a: LvalueRef<i32>) -> *mut Job {
        let this = this.as_ptr() as *mut Arena_Job__3_;
        let a = a.as_ptr() as *mut i32;
        if !(!((*this).free_).is_null()) {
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
        let mut s: *mut Arena_Job__3__Slot = (*this).free_;
        (*this).free_ = (*s).next;
        (*this).used_.prefix_inc();
        return {
            let __p: *mut Job = ((*s).mem.as_mut_ptr() as *mut ::libc::c_void).cast();
            Job::constructor_1(__p, *a);
            __p
        };
    }
    pub unsafe fn make_2_int(this: LvalueRef<Self>, a: RvalueRef<i32>) -> *mut Job {
        let this = this.as_ptr() as *mut Arena_Job__3_;
        let a = a.as_ptr() as *mut i32;
        if !(!((*this).free_).is_null()) {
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
        let mut s: *mut Arena_Job__3__Slot = (*this).free_;
        (*this).free_ = (*s).next;
        (*this).used_.prefix_inc();
        return {
            let __p: *mut Job = ((*s).mem.as_mut_ptr() as *mut ::libc::c_void).cast();
            Job::constructor_1(__p, *a);
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Str {
    pub p: *mut libc::c_char,
}
impl Str {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).p).write(c_strdup(s));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Str>>) {
        let o = o.as_ptr() as *const Str;
        Str::constructor_1(this, ((*o).p).cast_const());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Str>) {
        let o = o.as_ptr() as *mut Str;
        (&raw mut (*this).p).write({
            temporary!(__tmp_5: *mut ::libc::c_void = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = std::ptr::null_mut());
                exchange_6(LvalueRef::bind(&mut (*o).p), RvalueRef::bind(&mut __tmp_5))
            }
        });
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<Str>) -> LvalueRef<Str> {
        let o = o.as_ptr() as *mut Str;
        let this = this.as_ptr() as *mut Str;
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Str {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Str;
        c_free((*this).p as *mut ::libc::c_void);
    }
}
impl CopyAssignable for Str {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Str::constructor_2(LvalueRef::bind(src.as_ptr() as *const Str))
        );
        Str::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for Str {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Str::constructor_3(RvalueRef::bind(src.as_ptr() as *mut Str))
        );
        Str::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, SmallVec_Str__2_, |v| {
        temporary!(__tmp_7: [ Str ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<Str> = ZeroInitialization::zero_init());
        SmallVec_Str__2_::constructor_2(
            v,
            ParameterObject::bind(temporary!(
                __tmp_6 = CxxInitializerList::new(
                    temporary!(__tmp_7, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = &raw mut (*&raw mut __tmp_7)[0];
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.add(__i),
                                ));
                            }
                        });
                        Str::constructor_1(&raw mut (*&raw mut __tmp_7)[0], c"a".as_ptr());
                        _elements.constructed();
                        Str::constructor_1(&raw mut (*&raw mut __tmp_7)[1], c"b".as_ptr());
                        _elements.constructed();
                    }) as *const Str,
                    2
                )
            )),
        )
    });
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        SmallVec_Str__2_::is_inline(LvalueRef::bind(&raw const v)) as i32,
    );
    {
        temporary!(__tmp_8: Str = ZeroInitialization::zero_init());
        {
            let __object = &raw mut v;
            temporary!(__tmp_8, Str::constructor_1(&raw mut __tmp_8, c"c".as_ptr()));
            SmallVec_Str__2_::push_back_12(LvalueRef::bind(__object), RvalueRef::bind(&mut __tmp_8))
        }
    };
    SmallVec_Str__2_::emplace_back_10_const_char__ref_arr3arr(
        LvalueRef::bind(&raw mut v),
        &std::mem::transmute(*b"dd\0"),
    );
    object!(w, SmallVec_Str__2_::constructor_3(LvalueRef::bind(&v)));
    object!(m, SmallVec_Str__2_::constructor_4(RvalueRef::bind(&mut v)));
    libc::printf(
        c"%d %zu %zu\n".as_ptr() as *const libc::c_char,
        SmallVec_Str__2_::is_inline(LvalueRef::bind(&raw const m)) as i32,
        SmallVec_Str__2_::size(LvalueRef::bind(&raw const m)),
        SmallVec_Str__2_::size(LvalueRef::bind(&raw const v)),
    );
    {
        temporary!(__tmp_9: SmallVec_Str__2_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_9,
                SmallVec_Str__2_::constructor_3(&raw mut __tmp_9, LvalueRef::bind(&w))
            );
            SmallVec_Str__2_::copy_assign(
                LvalueRef::bind(&raw mut v),
                ParameterObject::bind(&mut __tmp_9),
            )
        }
    };
    {
        temporary!(__tmp_10: Str = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_10,
                Str::constructor_1(&raw mut __tmp_10, c"zz".as_ptr())
            );
            Str::copy_assign(
                LvalueRef::bind(
                    &raw mut (*((SmallVec_Str__2_::operator_index(
                        LvalueRef::bind(&raw mut v),
                        1_usize,
                    ))
                    .as_ptr() as *mut Str)),
                ),
                ParameterObject::bind(&mut __tmp_10),
            )
        }
    };
    {
        let mut __begin1: *mut Str = SmallVec_Str__2_::begin_15(LvalueRef::bind(&raw mut v));
        let mut __end1: *mut Str = SmallVec_Str__2_::end_16(LvalueRef::bind(&raw mut v));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *mut Str = &mut (*__begin1);
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*s).p);
        }
    }
    object!(one, SmallVec_Str__2_, |one| {
        temporary!(__tmp_12: [ Str ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_11: CxxInitializerList<Str> = ZeroInitialization::zero_init());
        SmallVec_Str__2_::constructor_2(
            one,
            ParameterObject::bind(temporary!(
                __tmp_11 = CxxInitializerList::new(
                    temporary!(__tmp_12, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = &raw mut (*&raw mut __tmp_12)[0];
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.add(__i),
                                ));
                            }
                        });
                        Str::constructor_1(&raw mut (*&raw mut __tmp_12)[0], c"q".as_ptr());
                        _elements.constructed();
                    }) as *const Str,
                    1
                )
            )),
        )
    });
    {
        temporary!(__tmp_13: SmallVec_Str__2_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_13,
                SmallVec_Str__2_::constructor_4(&raw mut __tmp_13, RvalueRef::bind(&mut one))
            );
            SmallVec_Str__2_::copy_assign(
                LvalueRef::bind(&raw mut v),
                ParameterObject::bind(&mut __tmp_13),
            )
        }
    };
    libc::printf(
        c"| %zu %s\n".as_ptr() as *const libc::c_char,
        SmallVec_Str__2_::size(LvalueRef::bind(&raw const v)),
        (*((SmallVec_Str__2_::operator_index(LvalueRef::bind(&raw mut v), 0_usize)).as_ptr()
            as *mut Str))
            .p,
    );
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        SmallVec_Str__2_::operator_index(LvalueRef::bind(&raw mut v), 7_usize);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                let e: *const std_out_of_range = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(a, Arena_Job__3_::constructor_1());
    object!(l, IList_Job_::constructor_1());
    let mut j: [*mut Job; 3] = [std::ptr::null_mut(); 3];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3) {
            'for_body: {
                IList_Job_::push(
                    LvalueRef::bind(&raw mut l),
                    LvalueRef::bind(
                        &mut (*({
                            j[(i) as usize] = Arena_Job__3_::make_2_int_ref(
                                LvalueRef::bind(&raw mut a),
                                LvalueRef::bind(&mut i),
                            );
                            j[(i) as usize]
                        })),
                    ),
                );
            }
            i.prefix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || unsafe {
        {
            temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_14 = 9);
                Arena_Job__3_::make_2_int(
                    LvalueRef::bind(&raw mut a),
                    RvalueRef::bind(&mut __tmp_14),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::printf(
                    c"full %d\n".as_ptr() as *const libc::c_char,
                    Arena_Job__3_::used(LvalueRef::bind(&raw const a)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    Arena_Job__3_::drop(LvalueRef::bind(&raw mut a), j[(1) as usize]);
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        IList_Job_::push(
            LvalueRef::bind(&raw mut l),
            LvalueRef::bind(
                &mut (*({
                    temporary!(__tmp_15 = 7);
                    Arena_Job__3_::make_2_int(
                        LvalueRef::bind(&raw mut a),
                        RvalueRef::bind(&mut __tmp_15),
                    )
                })),
            ),
        )
    };
    {
        let mut __begin1: IList_Job__It = IList_Job_::begin(LvalueRef::bind(&raw mut l));
        let mut __end1: IList_Job__It = IList_Job_::end(LvalueRef::bind(&raw mut l));
        'loop_: while IList_Job__It::operator_ne(LvalueRef::bind(&raw const __begin1), __end1) {
            'for_body: {
                let x: *mut Job =
                    &mut (*((IList_Job__It::operator_deref(LvalueRef::bind(&raw const __begin1)))
                        .as_ptr() as *mut Job));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*x).id);
            }
            IList_Job__It::operator_inc(LvalueRef::bind(&raw mut __begin1));
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Arena_Job__3_::used(LvalueRef::bind(&raw const a)),
    );
    0
}
pub unsafe fn raw_address_7(object: LvalueRef<Str>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Str;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn destroy_object_8(mut location: *mut Str) {
    {
        <Str as Destructible>::destroy(LvalueRef::bind(&raw mut (*location)));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct cpp2rust_library_ConstructedRange_Str_ptr_ {
    pub first: *mut Str,
    pub current: *mut *mut Str,
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_Str_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, current: LvalueRef<*mut Str>) {
        let current = current.as_ptr() as *mut *mut Str;
        (&raw mut (*this).first).write(*current);
        (&raw mut (*this).current).write(current);
        (&raw mut (*this).done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_Str_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut cpp2rust_library_ConstructedRange_Str_ptr_;
        if !((*this).done) {
            'loop_: while ((*this).first) != (*(*this).current) {
                'for_body: {
                    destroy_object_8(&mut (*(*this).first) as *mut Str);
                }
                (*this).first.prefix_inc();
            }
        }
    }
}
pub unsafe fn uninitialized_move_1(
    mut first: *mut Str,
    mut last: *mut Str,
    mut result: *mut Str,
) -> *mut Str {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_Str_ptr_::constructor_1(LvalueRef::bind(&mut result))
    );
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let __p: *mut Str = (raw_address_7(LvalueRef::bind(&mut (*result)))).cast();
                Str::constructor_3(__p, RvalueRef::bind(&mut (*first)));
                __p
            };
        }
        {
            result.prefix_inc();
            &(first.prefix_inc())
        };
    }
    constructed.done = true;
    return result;
}
pub unsafe fn destroy_2(mut first: *mut Str, mut last: *mut Str) {
    'loop_: while (first) != (last) {
        'for_body: {
            destroy_object_8(&mut (*first) as *mut Str);
        }
        first.prefix_inc();
    }
}
pub unsafe fn exchange_3(object: LvalueRef<*mut Str>, value: RvalueRef<*mut Str>) -> *mut Str {
    let object = object.as_ptr() as *mut *mut Str;
    let value = value.as_ptr() as *mut *mut Str;
    let mut old: *mut Str = *object;
    (*object) = *value;
    return old;
}
pub unsafe fn exchange_4(object: LvalueRef<u64>, value: RvalueRef<i32>) -> u64 {
    let object = object.as_ptr() as *mut u64;
    let value = value.as_ptr() as *mut i32;
    let mut old: u64 = *object;
    (*object) = (*value) as u64;
    return old;
}
pub unsafe fn exchange_5(object: LvalueRef<u64>, value: RvalueRef<u64>) -> u64 {
    let object = object.as_ptr() as *mut u64;
    let value = value.as_ptr() as *mut u64;
    let mut old: u64 = *object;
    (*object) = *value;
    return old;
}
pub unsafe fn exchange_6(
    object: LvalueRef<*mut libc::c_char>,
    value: RvalueRef<*mut ::libc::c_void>,
) -> *mut libc::c_char {
    let object = object.as_ptr() as *mut *mut libc::c_char;
    let value = value.as_ptr() as *mut *mut ::libc::c_void;
    let mut old: *mut libc::c_char = *object;
    (*object) = std::ptr::null_mut();
    return old;
}
pub unsafe fn __cpp2rust_init_globals() {}
