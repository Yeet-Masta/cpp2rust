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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Shape_ {
    __empty: EmptyObject,
}
impl std_default_delete_Shape_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Shape) {
        let this = this.as_ptr() as *const std_default_delete_Shape_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Shape>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Shape;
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
pub struct std_default_delete_Item_ {
    __empty: EmptyObject,
}
impl std_default_delete_Item_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Item) {
        let this = this.as_ptr() as *const std_default_delete_Item_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Item>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
                Pooled_Item_::operator_delete(__p as *mut ::libc::c_void, (40_usize) as usize);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub pointer_: *mut Shape,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Shape) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Shape) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut deleter: std_default_delete_Shape_ = <std_default_delete_Shape_>::default();
        std_default_delete_Shape_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub pointer_: *mut Item,
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Item) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Item) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_;
        let mut deleter: std_default_delete_Item_ = <std_default_delete_Item_>::default();
        std_default_delete_Item_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Shape) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Shape {
        let this = this.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Shape = (*this).data_.pointer_;
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Item) {
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Item__std_default_delete_Item__ {
    data_: std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_,
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Item {
        let this = this.as_ptr() as *const std_unique_ptr_Item__std_default_delete_Item__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Item__std_default_delete_Item__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Item__std_default_delete_Item__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Item = (*this).data_.pointer_;
                std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Item__std_default_delete_Item__,
    args_0: *const [libc::c_char; 5],
    args_1: RvalueRef<i32>,
) {
    let args_1 = args_1.as_ptr() as *mut i32;
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_unique_ptr_Item__std_default_delete_Item__::constructor_3_1(__return, {
            let __m = Pooled_Item_::operator_new((40_usize) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize);
                }
            });
            let __p = __m as *mut Item;
            Item::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_0 = {
                        let mut __tmp_1 = { (*args_0).as_ptr() };
                        std::slice::from_raw_parts(
                            __tmp_1,
                            (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                )),
                *args_1,
            );
            __p
        })
    };
    return;
}
pub static mut reused_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut list_2: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pooled_Item_ {
    __empty: EmptyObject,
}
impl Pooled_Item_ {
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut list_2)).is_null() {
            let mut p: *mut ::libc::c_void = *std::cell::LazyCell::force_mut(&mut *&raw mut list_2);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut list_2)) =
                *(p as *mut *mut ::libc::c_void);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut reused_1)).prefix_inc();
            return p;
        }
        return c_malloc(if (n) < (::std::mem::size_of::<*mut ::libc::c_void>()) {
            ::std::mem::size_of::<*mut ::libc::c_void>() as u64
        } else {
            n as u64
        } as usize);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void, mut n: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(c"pool %zu\n".as_ptr() as *const libc::c_char, n);
        (*(p as *mut *mut ::libc::c_void)) = *std::cell::LazyCell::force_mut(&mut *&raw mut list_2);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut list_2)) = p;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Item {
    pub __base: EmptyBase<Pooled_Item_>,
    pub name: Vec<libc::c_char>,
    pub k: i32,
}
impl Item {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        mut k: i32,
    ) {
        let n = n.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
            }
        });
        (&raw mut (*this).k).write(k);
    }
}
impl Destructible for Item {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Item;
        libc::printf(
            c"~Item %s\n".as_ptr() as *const libc::c_char,
            ((*this).name).as_ptr(),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
    }
}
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
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> i32,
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
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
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
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        libc::printf(c"shape new %zu\n".as_ptr() as *const libc::c_char, n);
        return throwing_operator_New_4(n);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void, mut n: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(c"shape delete %zu\n".as_ptr() as *const libc::c_char, n);
        c_free(p);
    }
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
        libc::printf(c"~Shape\n".as_ptr() as *const libc::c_char);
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
    pub a: i32,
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Shape::operator_delete(__p as *mut ::libc::c_void, (16_usize) as usize);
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
    pub unsafe fn area_virtual(this: LvalueRef<Const<Sq>>) -> i32 {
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
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        Shape::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).a).write(a);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Sq;
        return ((*this).a) * ((*this).a);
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
        (&raw mut (*this).a).write((*_a0).a);
    }
}
impl Destructible for Sq {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Sq;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        libc::printf(c"~Sq\n".as_ptr() as *const libc::c_char);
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
pub struct Rect {
    pub __base: Shape,
    pub a: i32,
    pub b: i32,
    pub c: i32,
}
impl Rect {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Rect>(c"4Rect"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rect>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Shape::operator_delete(__p as *mut ::libc::c_void, (24_usize) as usize);
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Rect::area(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const Shape, Rect, __base) as *const Rect,
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Rect>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Rect, __base) as *const Shape,
        ))
    }
}
impl Rect {
    unsafe fn delete_virtual(__p: *mut Rect) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rect {
    unsafe fn destroy_virtual(this: LvalueRef<Rect>) {
        let __p = this.as_ptr() as *mut Rect;
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Rect {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        Shape::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write(b);
        (&raw mut (*this).c).write(0);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Rect;
        return ((*this).a) * ((*this).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Rect>>) {
        let _a0 = _a0.as_ptr() as *const Rect;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write((*_a0).b);
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Rect>) {
        let _a0 = _a0.as_ptr() as *mut Rect;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write((*_a0).b);
        (&raw mut (*this).c).write((*_a0).c);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Arr {
    pub v: i32,
    pub s: Vec<libc::c_char>,
}
impl Arr {
    pub unsafe fn operator_new_arr(mut n: usize) -> *mut ::libc::c_void {
        libc::printf(
            c"arr new %d\n".as_ptr() as *const libc::c_char,
            ((n) >= ((3_usize).wrapping_mul(::std::mem::size_of::<Arr>() as usize))) as i32,
        );
        return c_malloc(n);
    }
    pub unsafe fn operator_delete_arr(mut p: *mut ::libc::c_void) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(c"arr delete\n".as_ptr() as *const libc::c_char);
        c_free(p);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(5);
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(
                c"x".as_ptr(),
                (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
impl Destructible for Arr {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Arr;
        libc::printf(c"~Arr %d\n".as_ptr() as *const libc::c_char, (*this).v);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Thrower {
    pub x: i32,
}
impl Thrower {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).x).write(v);
        if (v) < (0) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(v)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        libc::printf(c"t new\n".as_ptr() as *const libc::c_char);
        return c_malloc(n);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(c"t delete\n".as_ptr() as *const libc::c_char);
        c_free(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Maybe {
    pub x: i32,
}
impl Maybe {
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        return if *std::cell::LazyCell::force_mut(&mut *&raw mut fail_5) {
            std::ptr::null_mut()
        } else {
            c_malloc(n)
        };
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        c_free(p);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Maybe {
    fn default() -> Self {
        unsafe { Maybe { x: 3 } }
    }
}
pub static mut fail_5: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Self_ {
    pub n: i32,
}
impl Self_ {
    pub unsafe fn operator_delete(mut p: *mut Self_, mut _a1: u8) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(c"destroying %d\n".as_ptr() as *const libc::c_char, (*p).n);
        <Self_ as Destructible>::destroy(LvalueRef::bind(&raw mut (*p)));
        c_free(p as *mut ::libc::c_void);
    }
}
impl Destructible for Self_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Self_;
        libc::printf(c"~Self\n".as_ptr() as *const libc::c_char);
    }
}
#[repr(C, align(64))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wide {
    pub w: [i32; 20],
}
impl Wide {
    pub unsafe fn operator_new(mut n: usize, mut a: usize) -> *mut ::libc::c_void {
        libc::printf(
            c"wide %zu %zu\n".as_ptr() as *const libc::c_char,
            n,
            a as usize,
        );
        return c_aligned_malloc(n, a);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void, mut a: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        libc::printf(
            c"wide del %zu\n".as_ptr() as *const libc::c_char,
            a as usize,
        );
        c_free(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
    pub b: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i: *mut Item = {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __m = Pooled_Item_::operator_new((40_usize) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize);
                }
            });
            let __p = __m as *mut Item;
            Item::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_2 = std::slice::from_raw_parts(
                        c"one".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"one".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
                1,
            );
            __p
        }
    };
    let mut j: *mut Item = {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __m = Pooled_Item_::operator_new((40_usize) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize);
                }
            });
            let __p = __m as *mut Item;
            Item::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_3 = std::slice::from_raw_parts(
                        c"two".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
                2,
            );
            __p
        }
    };
    {
        let __p = i;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Pooled_Item_::operator_delete(__p as *mut ::libc::c_void, (40_usize) as usize);
        }
    };
    let mut k: *mut Item = {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let __m = Pooled_Item_::operator_new((40_usize) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize);
                }
            });
            let __p = __m as *mut Item;
            Item::constructor_1(
                __p,
                ParameterObject::bind(temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        c"three".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"three".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
                3,
            );
            __p
        }
    };
    libc::printf(
        c"%d %s %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut reused_1),
        ((*k).name).as_ptr(),
        (*j).k,
    );
    {
        let __p = j;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Pooled_Item_::operator_delete(__p as *mut ::libc::c_void, (40_usize) as usize);
        }
    };
    {
        let __p = k;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Pooled_Item_::operator_delete(__p as *mut ::libc::c_void, (40_usize) as usize);
        }
    };
    object!(v, CxxVector<*mut Shape>, |v| Constructor::construct(v, ()));
    CxxVector::push_back(
        (&mut v).bind_lvalue(),
        base_ptr!(
            {
                let __m = Shape::operator_new((16_usize) as usize);
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __m = __m.clone();
                    move || {
                        Shape::operator_delete(__m.clone(), (16_usize) as usize);
                    }
                });
                let __p = __m as *mut Sq;
                Sq::constructor_1(__p, 3);
                __p
            },
            __base
        ) as *mut Shape,
    );
    CxxVector::push_back(
        (&mut v).bind_lvalue(),
        base_ptr!(
            {
                let __m = Shape::operator_new((24_usize) as usize);
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __m = __m.clone();
                    move || {
                        Shape::operator_delete(__m.clone(), (24_usize) as usize);
                    }
                });
                let __p = __m as *mut Rect;
                Rect::constructor_1(__p, 2, 5);
                __p
            },
            __base
        ) as *mut Shape,
    );
    {
        let mut __begin1: RandomAccessIterator<*mut Shape> = (v).begin();
        let mut __end1: RandomAccessIterator<*mut Shape> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *mut Shape =
                *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut *mut Shape);
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                Shape::area_virtual(LvalueRef::bind(&raw const (*(s).cast_const()))),
            );
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut Shape> = (v).begin();
        let mut __end1: RandomAccessIterator<*mut Shape> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *mut Shape =
                *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut *mut Shape);
            {
                let __p = s;
                if !__p.is_null() {
                    let __p = __p as *mut Shape;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
    {
        object!(
            u,
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(base_ptr!(
                {
                    let __m = Shape::operator_new((16_usize) as usize);
                    let _unwind = ::libcc2rs::UnwindGuard::new({
                        let __m = __m.clone();
                        move || {
                            Shape::operator_delete(__m.clone(), (16_usize) as usize);
                        }
                    });
                    let __p = __m as *mut Sq;
                    Sq::constructor_1(__p, 4);
                    __p
                },
                __base
            )
                as *mut Shape)
        );
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            Shape::area_virtual(LvalueRef::bind(
                &raw const (*(std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(
                    LvalueRef::bind(&raw const u),
                ))
                .cast_const()),
            )),
        );
    }
    {
        object!(u, std_unique_ptr_Item__std_default_delete_Item__, |u| {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = 4);
                make_unique_0(
                    u,
                    &std::mem::transmute(*b"four\0"),
                    RvalueRef::bind(&mut __tmp_5),
                )
            }
        });
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*std_unique_ptr_Item__std_default_delete_Item__::operator_arrow(LvalueRef::bind(
                &raw const u,
            )))
            .k,
        );
    }
    let mut a: *mut Arr = {
        let __n = (3_usize) as usize;
        let __m = Arr::operator_new_arr((__n * 40 + 8) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                Arr::operator_delete_arr(__m.clone());
            }
        });
        (__m as *mut usize).write(__n);
        let __first = __m.byte_offset(8) as *mut Arr;
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = __first.clone();
            move |__i| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
            }
        });
        for __i in 0..__n {
            let __p = __first.clone().offset(__i as isize);
            Arr::constructor_1(__p);
            _elements.constructed();
        }
        (__m.byte_offset(8) as *mut Arr)
    };
    (*a.offset((1) as isize)).v = 7;
    {
        let __s =
            ::std::slice::from_raw_parts(c"yz".as_ptr(), libc::strlen(c"yz".as_ptr())).to_vec();
        ((*a.offset((2) as isize)).s).append_chars(&__s);
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (*a.offset((1) as isize)).v,
        ((*a.offset((2) as isize)).s).as_ptr(),
    );
    {
        let __p = a;
        if !__p.is_null() {
            let __m = __p as *mut ::libc::c_void;
            let __m = __m.byte_offset(-8);
            let __n = (__m as *mut usize).read();
            let __first = __m.byte_offset(8) as *mut Arr;
            for __i in (0..__n * 1).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
            }
            Arr::operator_delete_arr(__m);
        }
    };
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        {
            let __m = Thrower::operator_new((4_usize) as usize);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Thrower::operator_delete(__m.clone());
                }
            });
            let __p = __m as *mut Thrower;
            Thrower::constructor_1(__p, -4_i32);
            __p
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut e: i32 = *__thrown;
                libc::printf(c"caught %d\n".as_ptr() as *const libc::c_char, e);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut t: *mut Thrower = {
        let __m = Thrower::operator_new((4_usize) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                Thrower::operator_delete(__m.clone());
            }
        });
        let __p = __m as *mut Thrower;
        Thrower::constructor_1(__p, 4);
        __p
    };
    {
        let __p = t;
        if !__p.is_null() {
            Thrower::operator_delete(__p as *mut ::libc::c_void);
        }
    };
    let mut m: *mut Maybe = {
        let __m = Maybe::operator_new((4_usize) as usize);
        if __m.is_null() {
            __m as *mut Maybe
        } else {
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Maybe::operator_delete(__m.clone());
                }
            });
            let __p = __m as *mut Maybe;
            (__p).write(<Maybe>::default());
            __p
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*m).x);
    {
        let __p = m;
        if !__p.is_null() {
            Maybe::operator_delete(__p as *mut ::libc::c_void);
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut fail_5)) = true;
    m = {
        let __m = Maybe::operator_new((4_usize) as usize);
        if __m.is_null() {
            __m as *mut Maybe
        } else {
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    Maybe::operator_delete(__m.clone());
                }
            });
            let __p = __m as *mut Maybe;
            (__p).write(<Maybe>::default());
            __p
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((m).is_null()) as i32,
    );
    {
        let __p = m;
        if !__p.is_null() {
            Maybe::operator_delete(__p as *mut ::libc::c_void);
        }
    };
    let mut s: *mut Self_ = {
        let __m = c_malloc((4_usize) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                c_free(__m.clone());
            }
        });
        let __p = __m as *mut Self_;
        (__p).write(Self_ { n: 9 });
        __p
    };
    {
        let __p = s;
        if !__p.is_null() {
            Self_::operator_delete(__p.clone(), 0);
        }
    };
    let mut w: *mut Wide = {
        let __m = Wide::operator_new((128_usize) as usize, 64_usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                Wide::operator_delete(__m.clone(), 64_usize);
            }
        });
        let __p = __m as *mut Wide;
        (__p).write(<Wide>::default());
        __p
    };
    (*w).w[(3) as usize] = 4;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*w).w[(3) as usize],
        (*w).w[(19) as usize],
    );
    {
        let __p = w;
        if !__p.is_null() {
            Wide::operator_delete(__p as *mut ::libc::c_void, 64_usize);
        }
    };
    let mut buf: libcc2rs::Aligned<[libc::c_char; 256], libcc2rs::Align8> =
        libcc2rs::Aligned::new([0 as libc::c_char; 256]);
    let mut q: *mut P = {
        let __n = (4_usize) as usize;
        let __m = buf.value.as_mut_ptr() as *mut ::libc::c_void;
        let __first = __m as *mut P;
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(P { a: 1, b: 2 });
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(P { a: 3, b: 0_i32 });
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(<P>::default());
        }
        (__m as *mut P)
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*q.offset((0) as isize)).b,
        (*q.offset((1) as isize)).a,
        (*q.offset((3) as isize)).b,
    );
    let mut z: *mut i32 = {
        let __n = (5_usize) as usize;
        let __m = buf.value.as_mut_ptr() as *mut ::libc::c_void;
        let __first = __m as *mut i32;
        for __i in 0..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(0_i32);
        }
        (__m as *mut i32)
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *z.offset((4) as isize),
    );
    let mut g: *mut [i32; 3] = {
        let __n = (2_usize) as usize;
        let __m = buf.value.as_mut_ptr() as *mut ::libc::c_void;
        let __first = __m as *mut [i32; 3];
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write([1, 2, 3]);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write([4, 5, 0_i32]);
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write([0; 3]);
        }
        (__m as *mut [i32; 3])
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*g.offset((1) as isize))[(1) as usize],
        (*g.offset((1) as isize))[(2) as usize],
    );
    let mut c: *const Thrower = {
        let __m = Thrower::operator_new((4_usize) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                Thrower::operator_delete(__m.clone());
            }
        });
        let __p = __m as *mut Thrower;
        Thrower::constructor_1(__p, 8);
        __p
    };
    {
        let __p = c;
        if !__p.is_null() {
            let __p = (__p as *mut ::libc::c_void) as *mut Thrower;
            Thrower::operator_delete(__p as *mut ::libc::c_void);
        }
    };
    0
}
pub unsafe fn current_new_handler_6() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_7)));
}
pub unsafe fn get_new_handler_8() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_6()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_7: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<*mut Shape>>,
    mut n: usize,
) -> *mut *mut Shape {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Shape>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<*mut Shape>() as u64) as usize)
    {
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
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<*mut Shape>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_10();
    }
    return <CxxAllocator<*mut Shape> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_10() {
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
pub unsafe fn throwing_operator_New_4(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_8();
        if (handler).is_none() {
            throwing___throw_bad_alloc_10();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
impl MoveAssignable for std_unique_ptr_Item__std_default_delete_Item__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Item__std_default_delete_Item__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Shape__std_default_delete_Shape__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const reused_1);
    std::cell::LazyCell::force(&*&raw const list_2);
    std::cell::LazyCell::force(&*&raw const fail_5);
}
