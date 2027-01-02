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
pub struct std_default_sentinel_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__ {
    base_: std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___false__
{
    type DifferenceType = i64;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *mut std_coroutine_handle_void_;
    type Reference = LvalueRef<std_coroutine_handle_void_>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__ {
    base_: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_coroutine_handle_void___true__
{
    type DifferenceType = i64;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *const std_coroutine_handle_void_;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__double__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<f64>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut f64;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__double__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: f64,
}
impl std___cpp2rust_tuple_elements_0__double__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__char__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<libc::c_char>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut libc::c_char;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__char__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: libc::c_char,
}
impl std___cpp2rust_tuple_elements_0__char__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__double__int_>,
) -> LvalueRef<f64> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__double__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__char__int_>,
) -> LvalueRef<libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__char__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_double__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<f64>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut f64;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__double__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_double__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_double__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__double__int_,
}
impl std_tuple_char__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<libc::c_char>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut libc::c_char;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__char__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_char__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_char__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__char__int_,
}
pub unsafe fn get_4(t: RvalueRef<std_tuple_double__int_>) -> RvalueRef<f64> {
    let t = t.as_ptr() as *mut std_tuple_double__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut f64,
    );
}
pub unsafe fn get_5(t: RvalueRef<std_tuple_double__int_>) -> RvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_double__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_6(t: RvalueRef<std_tuple_char__int_>) -> RvalueRef<libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_char__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut libc::c_char,
    );
}
pub unsafe fn get_7(t: RvalueRef<std_tuple_char__int_>) -> RvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_char__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> *mut std_coroutine_handle_void_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *const std_coroutine_handle_void_;
    {
        return Box::leak(Box::new(*args)) as *mut std_coroutine_handle_void_;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> *mut std_coroutine_handle_void_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *mut std_coroutine_handle_void_;
    {
        return Box::leak(Box::new(*args)) as *mut std_coroutine_handle_void_;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_10(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> *mut std_coroutine_handle_void_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *const std_coroutine_handle_void_;
    {
        return __cpp2rust_new_node_8(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> *mut std_coroutine_handle_void_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let args = args.as_ptr() as *mut std_coroutine_handle_void_;
    {
        return __cpp2rust_new_node_9(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    mut object: *mut std_coroutine_handle_void_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_13(
    __return: *mut CxxAllocator<std_coroutine_handle_void_>,
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_14(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let b = b.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_15(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let b = b.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    let other = other.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_17(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    let b = b.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    let other = other.as_ptr() as *const CxxAllocator<std_coroutine_handle_void_>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_coroutine_traits_std_optional_int___std_optional_int___std_optional_int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_void_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).address_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_void_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_void_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Generator_int__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Generator_int__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<Generator_int__promise_type>,
    ) -> std_coroutine_handle_Generator_int__promise_type_ {
        let promise = promise.as_ptr() as *mut Generator_int__promise_type;
        return std_coroutine_handle_Generator_int__promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                (promise) as *mut ::libc::c_void,
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Generator_int__promise_type_ {
        let mut result: std_coroutine_handle_Generator_int__promise_type_ =
            <std_coroutine_handle_Generator_int__promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Generator_int__promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_Generator_int__promise_type_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Generator_int__promise_type_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_Generator_int__promise_type_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Generator_int__promise_type> {
        let this = this.as_ptr() as *const std_coroutine_handle_Generator_int__promise_type_;
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise((*this).address_))
                as *mut Generator_int__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_Generator_int__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Generator_int__promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<Generator_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise =  promise.as_ptr() as *mut Generator_std_basic_string_char___promise_type  ; return std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(   (promise ) as *mut ::libc::c_void    ) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this =  this.as_ptr() as *const std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return libcc2rs::coroutine::done( ( * this ) . address_  ) ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::resume( ( * this ) . address_  ) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this =  this.as_ptr() as *const std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; libcc2rs::coroutine::destroy( ( * this ) . address_  ) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Generator_std_basic_string_char___promise_type > { let this =  this.as_ptr() as *const std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_  ; return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise( ( * this ) . address_  ) ) as *mut Generator_std_basic_string_char___promise_type ) ) ) ;
} }
impl Default for std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { unsafe { std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Detached_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Detached_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Detached_promise_type_ {
        let mut result: std_coroutine_handle_Detached_promise_type_ =
            <std_coroutine_handle_Detached_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Detached_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Detached_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Detached_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_Opt_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Opt_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Opt_promise_type_ {
        let mut result: std_coroutine_handle_Opt_promise_type_ =
            <std_coroutine_handle_Opt_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Opt_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Opt_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Opt_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_always {
    __empty: EmptyObject,
}
impl std_suspend_always {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_always;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_always;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_never {
    __empty: EmptyObject,
}
impl std_suspend_never {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_never;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    pub __slots_: *mut *mut std_coroutine_handle_void_,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_coroutine_handle_void_,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr()
            as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *mut std_coroutine_handle_void_;
    type Reference = LvalueRef<std_coroutine_handle_void_>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    pub __slots_: *mut *mut std_coroutine_handle_void_,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_coroutine_handle_void_,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = *const std_coroutine_handle_void_;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_19(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_eq_20(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_;
    return ((*a).__position_) == ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ {
    slots_: *mut *mut std_coroutine_handle_void_,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<std_coroutine_handle_void_>,
}
impl std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>,
        >,
    ) {
        let other =  other.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_13(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let other =  other.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return {
            let _index: usize = (*this).size_;
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , )
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return {
            let _index: usize = (*this).size_;
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__const_iterator ( LvalueRef::bind(this ) , _index , )
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<std_coroutine_handle_void_> {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return LvalueRef ::bind ( & mut ( * ((std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , 0_usize , ) ).as_ptr() as *mut std_coroutine_handle_void_ ) ) ) ;
    }
    pub unsafe fn push_back_45(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let value = value.as_ptr() as *const std_coroutine_handle_void_;
        {
            let __object = this;
            let _value: *mut std_coroutine_handle_void_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__new_63_const_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__link_back ( LvalueRef::bind(__object) , _value , )
        };
    }
    pub unsafe fn push_back_46(
        this: LvalueRef<Self>,
        value: RvalueRef<std_coroutine_handle_void_>,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let value = value.as_ptr() as *mut std_coroutine_handle_void_;
        {
            let __object = this;
            let _value: *mut std_coroutine_handle_void_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__new_63_struct_std_coroutine_handle_void_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__link_back ( LvalueRef::bind(__object) , _value , )
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        (*this).size_.prefix_dec();
        {
            let _value: *mut std_coroutine_handle_void_ = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__delete ( LvalueRef::bind(this ) , _value , )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        {
            let _value: *mut std_coroutine_handle_void_ = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__delete ( LvalueRef::bind(this ) , _value , )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_front ( LvalueRef::bind(this ) , ) ;
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut std_coroutine_handle_void_) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        __cpp2rust_delete_12(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let other =  other.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let other =  other.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        if {
            let _a: *const CxxAllocator<std_coroutine_handle_void_> = &(*this).allocator_;
            let _b: *const CxxAllocator<std_coroutine_handle_void_> = &(*other).allocator_;
            __cpp2rust_same_allocator_14(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
        } else {
            {
                let mut position : std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
                'loop_: while {
                    temporary!(__tmp_0: std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ = ZeroInitialization::zero_init());
                    !({
                        let _a: *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_  = & position ;
                        temporary!(__tmp_0 = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) );
                        operator_eq_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_0))
                    })
                } {
                    'for_body: {
                        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut std_coroutine_handle_void_ ) ) ) , ) ;
                    }
                    std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut position ) , ) ;
                }
            }
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ {
        let this =  this.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ {
        let this =  this.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut std_coroutine_handle_void_ = Box::leak(
            (0..checked_array_size_21(capacity))
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut std_coroutine_handle_void_]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut std_coroutine_handle_void_>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut std_coroutine_handle_void_) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__reserve_one ( LvalueRef::bind(this ) , ) ;
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
        mut last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && (!({
                let _a: *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ =
                    &first;
                operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        {
            ( * ((std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , assigned , ) ).as_ptr() as *mut std_coroutine_handle_void_ ) ) =   * ((std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const std_coroutine_handle_void_ )   ;
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_back ( LvalueRef::bind(this ) , ) ;
        }
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    unsafe fn __new_63_const_struct_std_coroutine_handle_void__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> *mut std_coroutine_handle_void_ {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let args = args.as_ptr() as *const std_coroutine_handle_void_;
        return __cpp2rust_new_element_10(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_struct_std_coroutine_handle_void_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_coroutine_handle_void_>,
    ) -> *mut std_coroutine_handle_void_ {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let args = args.as_ptr() as *mut std_coroutine_handle_void_;
        return __cpp2rust_new_element_11(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
        mut last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_,
    ) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        'loop_: while !({
            let _a: *const std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ = &first;
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const std_coroutine_handle_void_ ) ) ) , ) ;
            std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
    }
}
impl Destructible
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut std_coroutine_handle_void_>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>,
        >,
    ) -> LvalueRef<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>
    {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let other =  other.as_ptr() as *const std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<std_coroutine_handle_void_> = &(*this).allocator_;
                let _b: *const CxxAllocator<std_coroutine_handle_void_> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<std_coroutine_handle_void_> =
                    &mut (*this).allocator_;
                let _other: *const CxxAllocator<std_coroutine_handle_void_> = &(*other).allocator_;
                __cpp2rust_copy_allocator_18(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                let _last: std___cpp2rust_deque_iterator_std_coroutine_handle_void___true_  = std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::assign_15_class_std___cpp2rust_deque_iterator_struct_std_coroutine_handle_void___true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
        >,
    ) -> LvalueRef<std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___>
    {
        let this =  this.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        let other =  other.as_ptr() as *mut std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___  ;
        if (this) != (other) {
            std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::clear(
                LvalueRef::bind(this),
            );
            if {
                let _a: *const CxxAllocator<std_coroutine_handle_void_> = &(*this).allocator_;
                let _b: *const CxxAllocator<std_coroutine_handle_void_> = &(*other).allocator_;
                __cpp2rust_takes_memory_15(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<std_coroutine_handle_void_> =
                        &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<std_coroutine_handle_void_> =
                        &mut (*other).allocator_;
                    __cpp2rust_move_allocator_16(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
pub static mut nullopt_23: std::cell::LazyCell<std_nullopt_t> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_nullopt_t = ZeroInitialization::zero_init();
            std_nullopt_t::constructor_1(&raw mut __v, 0);
            __v
        }
    });
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            LvalueRef::bind(value),
        );
    }
}
impl std_optional_int_ {
    pub unsafe fn constructor_6_2(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__25: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: std_nullopt_t) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_optional_int_;
        return LvalueRef::bind(&mut (*this).__base.anon_24.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_or_34_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.as_ptr() as *const std_optional_int_;
        let other = other.as_ptr() as *mut i32;
        if (*this).__base.has_value_ {
            return (*this).__base.anon_24.value_;
        }
        return (*other) as i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_24).write(anon_24 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_24).write(anon_24 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_24 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_24: anon_24,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_24).write(anon_24 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_optional_int_ {}
impl std_optional_int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Generator_int__promise_type {
    pub value: *const i32,
    pub e: ExceptionPtr,
}
impl Generator_int__promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Generator_int_) {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
        Generator_int_::constructor_2(
            __return,
            std_coroutine_handle_Generator_int__promise_type_::from_promise(LvalueRef::bind(
                &mut (*this),
            )),
        );
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value(
        this: LvalueRef<Self>,
        v: LvalueRef<Const<i32>>,
    ) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
        let v = v.as_ptr() as *const i32;
        (*this).value = v;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Generator_int__promise_type;
        ::libcc2rs::rethrow();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Generator_int__promise_type>) {
        let _a0 = _a0.as_ptr() as *mut Generator_int__promise_type;
        (&raw mut (*this).value).write((*_a0).value);
        (&raw mut (*this).e).write(::std::mem::take(&mut (*_a0).e));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(std::ptr::null());
        (&raw mut (*this).e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Generator_int__iterator {
    h: std_coroutine_handle_Generator_int__promise_type_,
}
impl Generator_int__iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_Generator_int__promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<Generator_int__iterator> {
        let this = this.as_ptr() as *mut Generator_int__iterator;
        std_coroutine_handle_Generator_int__promise_type_::resume(LvalueRef::bind(
            &raw const (*this).h,
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const Generator_int__iterator;
        return LvalueRef::bind(
            &(*(*((std_coroutine_handle_Generator_int__promise_type_::promise(LvalueRef::bind(
                &raw const (*this).h,
            )))
            .as_ptr() as *mut Generator_int__promise_type))
                .value),
        );
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_default_sentinel_t,
    ) -> bool {
        let this = this.as_ptr() as *const Generator_int__iterator;
        return std_coroutine_handle_Generator_int__promise_type_::done(LvalueRef::bind(
            &raw const (*this).h,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Generator_int_ {
    h: std_coroutine_handle_Generator_int__promise_type_,
}
impl Generator_int_ {
    pub unsafe fn begin(this: LvalueRef<Self>) -> Generator_int__iterator {
        let this = this.as_ptr() as *mut Generator_int_;
        std_coroutine_handle_Generator_int__promise_type_::resume(LvalueRef::bind(
            &raw const (*this).h,
        ));
        return {
            let mut __v: Generator_int__iterator = ZeroInitialization::zero_init();
            Generator_int__iterator::constructor_1(&raw mut __v, (*this).h);
            __v
        };
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> std_default_sentinel_t {
        let this = this.as_ptr() as *mut Generator_int_;
        return <std_default_sentinel_t>::default();
    }
    unsafe fn constructor_2(
        this: *mut Self,
        mut h: std_coroutine_handle_Generator_int__promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
}
impl Destructible for Generator_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Generator_int_;
        std_coroutine_handle_Generator_int__promise_type_::destroy(LvalueRef::bind(
            &raw const (*this).h,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Generator_std_basic_string_char___promise_type {
    pub value: *const Vec<libc::c_char>,
    pub e: ExceptionPtr,
}
impl Generator_std_basic_string_char___promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ) ;
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value(
        this: LvalueRef<Self>,
        v: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> std_suspend_always {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        let v = v.as_ptr() as *const Vec<libc::c_char>;
        (*this).value = v;
        return <std_suspend_always>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        ::libcc2rs::rethrow();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Generator_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Generator_std_basic_string_char___promise_type;
        (&raw mut (*this).value).write((*_a0).value);
        (&raw mut (*this).e).write(::std::mem::take(&mut (*_a0).e));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(std::ptr::null());
        (&raw mut (*this).e).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Generator_std_basic_string_char___iterator { h : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Generator_std_basic_string_char___iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut h: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
    pub unsafe fn operator_inc(
        this: LvalueRef<Self>,
    ) -> LvalueRef<Generator_std_basic_string_char___iterator> {
        let this = this.as_ptr() as *mut Generator_std_basic_string_char___iterator;
        std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const Generator_std_basic_string_char___iterator;
        return LvalueRef ::bind ( & ( * ( * ((std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ).as_ptr() as *mut Generator_std_basic_string_char___promise_type ) ) . value ) ) ;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        mut _a0: std_default_sentinel_t,
    ) -> bool {
        let this = this.as_ptr() as *const Generator_std_basic_string_char___iterator;
        return std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::done ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { h : std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn begin(this: LvalueRef<Self>) -> Generator_std_basic_string_char___iterator {
        let this = this.as_ptr()
            as *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
        return {
            let mut __v: Generator_std_basic_string_char___iterator =
                ZeroInitialization::zero_init();
            Generator_std_basic_string_char___iterator::constructor_1(&raw mut __v, (*this).h);
            __v
        };
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> std_default_sentinel_t {
        let this = this.as_ptr()
            as *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return <std_default_sentinel_t>::default();
    }
    unsafe fn constructor_2(
        this: *mut Self,
        mut h: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_,
    ) {
        (&raw mut (*this).h).write(h);
    }
}
impl Destructible
    for Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(&raw const ( * this ) . h ) , ) ;
    }
}
pub unsafe fn iota_32(__return: *mut Generator_int_, mut from: i32, mut to: i32) {
    let __promise = {
        let __p: *mut Generator_int__promise_type =
            Box::leak(Box::new(<Generator_int__promise_type>::zero_init()));
        Generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &from;
                let _ = &to;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_1: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_always = temporary!(
                            __tmp_1 = Generator_int__promise_type::initial_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_2: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { 'loop_: while   ( from ) != ( to )   { 'for_body: { { temporary!(__tmp_3: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_1: *mut std_suspend_always  = temporary!(__tmp_3 = Generator_int__promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & from ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_4: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) } } ;
} from .prefix_inc() ;
} } Generator_int__promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Generator_int__promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_5: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_2: *mut std_suspend_always = temporary!(
                            __tmp_5 = Generator_int__promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_2),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_6: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_2)))
                    }
                };
            }
        }
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node {
    pub v: i32,
    pub l: *mut Node,
    pub r: *mut Node,
}
pub unsafe fn walk_33(__return: *mut Generator_int_, mut n: *mut Node) {
    let __promise = {
        let __p: *mut Generator_int__promise_type =
            Box::leak(Box::new(<Generator_int__promise_type>::zero_init()));
        Generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_7: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_3: *mut std_suspend_always = temporary!(
                            __tmp_7 = Generator_int__promise_type::initial_suspend(
                                LvalueRef::bind(&raw mut (*__promise)),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_3),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_8: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_3)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { if ! ( ! ( n ).is_null() ) { Generator_int__promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} { temporary!(__tmp_9: Generator_int_ = ZeroInitialization::zero_init()); let __range1 : *mut Generator_int_ = temporary!(__tmp_9, walk_33 ( &raw mut __tmp_9 , ( * n ) . l , ) ) ;
;
;
let mut __begin1 : Generator_int__iterator = Generator_int_::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
;
;
let mut __end1 : std_default_sentinel_t = Generator_int_::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
;
;
'loop_: while ! ( Generator_int__iterator :: operator_eq ( LvalueRef::bind(&raw const __begin1 ) , __end1 , ) ) { 'for_body: { let mut v : i32 =   * ((Generator_int__iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const i32 )   ;
;
;
{ temporary!(__tmp_10: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_4: *mut std_suspend_always  = temporary!(__tmp_10 = Generator_int__promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & v ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_11: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_11 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) } } ;
} Generator_int__iterator :: operator_inc ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
} } { temporary!(__tmp_12: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_5: *mut std_suspend_always  = temporary!(__tmp_12 = Generator_int__promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & ( * n ) . v ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_13: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_13 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , ) } } ;
{ temporary!(__tmp_14: Generator_int_ = ZeroInitialization::zero_init()); let __range1 : *mut Generator_int_ = temporary!(__tmp_14, walk_33 ( &raw mut __tmp_14 , ( * n ) . r , ) ) ;
;
;
let mut __begin1 : Generator_int__iterator = Generator_int_::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
;
;
let mut __end1 : std_default_sentinel_t = Generator_int_::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
;
;
'loop_: while ! ( Generator_int__iterator :: operator_eq ( LvalueRef::bind(&raw const __begin1 ) , __end1 , ) ) { 'for_body: { let mut v : i32 =   * ((Generator_int__iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const i32 )   ;
;
;
{ temporary!(__tmp_15: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_6: *mut std_suspend_always  = temporary!(__tmp_15 = Generator_int__promise_type::yield_value ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & v ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_16: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_16 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , ) } } ;
} Generator_int__iterator :: operator_inc ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
} } } Generator_int__promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Generator_int__promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_17: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_7: *mut std_suspend_always = temporary!(
                            __tmp_17 = Generator_int__promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_7),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_18: std_coroutine_handle_Generator_int__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , std_coroutine_handle_Generator_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_18 = std_coroutine_handle_Generator_int__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_7)))
                    }
                };
            }
        }
    });
}
pub unsafe fn words_34(
    __return: *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    v: ParameterObject<CxxVector<Vec<libc::c_char>>>,
) {
    let v = v.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let v = {
        let __p: *mut CxxVector<Vec<libc::c_char>> =
            Box::leak(Box::new(<CxxVector<Vec<libc::c_char>>>::zero_init()));
        Constructor::construct(__p, ((v).bind_rvalue(),));
        __p
    };
    let __promise = {
        let __p: *mut Generator_std_basic_string_char___promise_type = Box::leak(Box::new(
            <Generator_std_basic_string_char___promise_type>::zero_init(),
        ));
        Generator_std_basic_string_char___promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    Generator_std_basic_string_char___promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_v = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = v;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_19: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_8: *mut std_suspend_always = temporary!(
                            __tmp_19 =
                                Generator_std_basic_string_char___promise_type::initial_suspend(
                                    LvalueRef::bind(&raw mut (*__promise)),
                                )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_8),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_20: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_20 = std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_8)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { ;
let mut __begin1 : RandomAccessIterator<Vec<libc::c_char>> = (  * v   ).begin() ;
;
;
let mut __end1 : RandomAccessIterator<Vec<libc::c_char>> = (  * v   ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let w : *mut Vec<libc::c_char> = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ;
;
;
{ temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_21: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_9: *mut std_suspend_always  = temporary!(__tmp_21 =   { let __object = &raw mut ( * __promise ) ; temporary!(__tmp_22 = {let mut __tmp2 =  (  * w   ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"." .as_ptr()  , (0..).position(|i| *(c"." .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); Generator_std_basic_string_char___promise_type::yield_value ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_22 ) , ) }   ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_23: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) } } ;
} } ::libcc2rs::throw_unsafe({ let __p: *mut std_runtime_error  = Box::leak(Box::new(<std_runtime_error >::zero_init())); std_runtime_error::constructor_2(__p, c"out of words" .as_ptr() ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new( base_ptr!(__p, __base) as *mut std_exception  )), ]) ;
} Generator_std_basic_string_char___promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Generator_std_basic_string_char___promise_type::unhandled_exception(
                            LvalueRef::bind(&raw mut (*__promise)),
                        );
                    })
                    .await;
                }
                {
                    temporary!(__tmp_24: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_10: *mut std_suspend_always = temporary!(
                            __tmp_24 =
                                Generator_std_basic_string_char___promise_type::final_suspend(
                                    LvalueRef::bind(&raw mut (*__promise)),
                                )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_25: std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = std_coroutine_handle_Generator_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_10),
                        ))
                    }
                };
            }
        }
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Scheduler {
    pub ready: std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___,
}
impl Scheduler {
    pub unsafe fn next(this: LvalueRef<Self>) -> A_35 {
        let this = this.as_ptr() as *mut Scheduler;
        return A_35 { s: &mut (*this) };
    }
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Scheduler;
        'loop_: while ! ( std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::empty ( LvalueRef::bind(&raw const ( * this ) . ready ) , ) ) { let mut h : std_coroutine_handle_void_ =   * ((std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::front_41 ( LvalueRef::bind(&raw mut ( * this ) . ready ) , ) ).as_ptr() as *mut std_coroutine_handle_void_ )   ;
;
;
std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::pop_front ( LvalueRef::bind(&raw mut ( * this ) . ready ) , ) ;
std_coroutine_handle_void_::resume ( LvalueRef::bind(&raw const h ) , ) ;
}
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Scheduler>>) {
        let _a0 = _a0.as_ptr() as *const Scheduler;
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_7(&raw mut (*this).ready, LvalueRef::bind(& ( * _a0 ) . ready )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ready));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Scheduler>) {
        let _a0 = _a0.as_ptr() as *mut Scheduler;
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_9(&raw mut (*this).ready, RvalueRef::bind(& mut ( * _a0 ) . ready )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ready));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_1(&raw mut (*this).ready) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).ready));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A_35 {
    pub s: *mut Scheduler,
}
impl A_35 {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut A_35;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut A_35;
        std_deque_std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::push_back_45 ( LvalueRef::bind(&raw mut ( * ( * this ) . s ) . ready ) , LvalueRef ::bind ( & h ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A_35;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Detached_promise_type {
    __empty: EmptyObject,
}
impl Detached_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Detached {
        let this = this.as_ptr() as *mut Detached_promise_type;
        return <Detached>::default();
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Detached_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Detached_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Detached_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Detached_promise_type;
        match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
            ::libcc2rs::rethrow();
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                    let e: *mut std_exception = __thrown;
                    libc::printf(
                        c"unhandled %s\n".as_ptr() as *const libc::c_char,
                        std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                    );
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Detached {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ThrowsInSuspend {
    __empty: EmptyObject,
}
impl ThrowsInSuspend {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut ThrowsInSuspend;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut ThrowsInSuspend;
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_logic_error = Box::leak(Box::new(<std_logic_error>::zero_init()));
                std_logic_error::constructor_2(__p, c"suspend".as_ptr());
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
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut ThrowsInSuspend;
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Truth {
    pub b: bool,
}
impl Truth {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Truth;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Truth;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Truth;
        return (*this).b;
    }
}
pub unsafe fn worker_36(s: LvalueRef<Scheduler>, mut id: i32, mut n: i32) -> Detached {
    let s = s.as_ptr() as *mut Scheduler;
    let __promise = Box::leak(Box::<Detached_promise_type>::new(
        <Detached_promise_type>::default(),
    )) as *mut Detached_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Detached_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &s;
                let _ = &id;
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_26: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_11: *mut std_suspend_never = temporary!(
                            __tmp_26 = Detached_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_11),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_27: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_11 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_27 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_11)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut left : i32 = 0_i32 ;
let mut r : i32 = 0_i32 ;
goto_block! ( { '__entry: { left = n ;
;
;
} 'again: { { temporary!(__tmp_28: A_35 = ZeroInitialization::zero_init());{ let __awaiter_12: *mut A_35  = temporary!(__tmp_28 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_29: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) } } ;
libc:: printf ( c"worker %d left %d\n" .as_ptr() as *const libc::c_char ,   id   ,   left   , ) ;
if   (   * left .prefix_dec()   ) > ( 0 )   { goto!('again) ;
} if { temporary!(__tmp_30: Truth = ZeroInitialization::zero_init());temporary!(__tmp_32: Truth = ZeroInitialization::zero_init());( { let __awaiter_13: *mut Truth  = temporary!(__tmp_30 = Truth { b : ( ( id ) == ( 1 ) ) , } ) ;if !(Truth::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_31: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());Truth::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_31 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Truth::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) } ) && ( ! ( { let __awaiter_14: *mut Truth  = temporary!(__tmp_32 = Truth { b : false , } ) ;if !(Truth::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_33: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());Truth::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_33 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Truth::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , ) } ) ) } { libc:: printf ( c"yes %d\n" .as_ptr() as *const libc::c_char ,   id   , ) ;
} 'loop_: while { temporary!(__tmp_34: Truth = ZeroInitialization::zero_init());{ let __awaiter_15: *mut Truth  = temporary!(__tmp_34 = Truth { b : ( ( left .postfix_inc() ) < ( 1 ) ) , } ) ;if !(Truth::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_35: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());Truth::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_35 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Truth::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) } } { { temporary!(__tmp_36: A_35 = ZeroInitialization::zero_init());{ let __awaiter_16: *mut A_35  = temporary!(__tmp_36 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_37: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_37 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , ) } } ;
} r = if { temporary!(__tmp_38: Truth = ZeroInitialization::zero_init());{ let __awaiter_17: *mut Truth  = temporary!(__tmp_38 = Truth { b : true , } ) ;if !(Truth::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_39: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());Truth::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_39 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Truth::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , ) } } { 5 } else { if { temporary!(__tmp_40: Truth = ZeroInitialization::zero_init());{ let __awaiter_18: *mut Truth  = temporary!(__tmp_40 = Truth { b : false , } ) ;if !(Truth::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_41: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());Truth::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_41 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Truth::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , ) } } { 6 } else { 7 } } ;
;
;
libc:: printf ( c"%d r %d\n" .as_ptr() as *const libc::c_char ,   id   ,   r   , ) ;
match ::libcc2rs::coroutine::catch::<()>(&["St11logic_error", ], async { unsafe { { temporary!(__tmp_42: ThrowsInSuspend = ZeroInitialization::zero_init());{ let __awaiter_19: *mut ThrowsInSuspend  = temporary!(__tmp_42 = <ThrowsInSuspend >::default() ) ;if !(ThrowsInSuspend::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_43: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());ThrowsInSuspend::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_43 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ThrowsInSuspend::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) } } ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<*mut std_logic_error >("St11logic_error") { let e : *mut std_logic_error = __thrown ;
libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   std_logic_error::what_virtual ( LvalueRef::bind(&raw const ( * e ) ) , )   , ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
let mut __do_while = true ;
'loop_: while __do_while || ( true ) { __do_while = false ;
{ temporary!(__tmp_44: A_35 = ZeroInitialization::zero_init());{ let __awaiter_20: *mut A_35  = temporary!(__tmp_44 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_45: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_45 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) } } ;
if   ( left ) > ( 3 )   { break ;
} left .postfix_inc() ;
} switch! ( match id { __v if __v == 1  => { { temporary!(__tmp_46: A_35 = ZeroInitialization::zero_init());{ let __awaiter_21: *mut A_35  = temporary!(__tmp_46 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_47: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_47 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , ) } } ;
;
;
}, __v if __v == 2  => { libc:: printf ( c"case 2 (%d)\n" .as_ptr() as *const libc::c_char ,   id   , ) ;
break ;
}, _ => { Detached_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
}, } ) ;
{ temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_48: Vec<libc::c_char> = ZeroInitialization::zero_init());::libcc2rs::throw_unsafe({ let __p: *mut std_runtime_error  = Box::leak(Box::new(<std_runtime_error >::zero_init())); std_runtime_error::constructor_1(__p, LvalueRef::bind(temporary!(__tmp_48 = {let mut __s = ::std::slice::from_raw_parts( c"end " .as_ptr()  , libc::strlen( c"end " .as_ptr()  )).to_vec(); __s.extend_from_slice( &(*temporary!(__tmp_49 = i32::format_into( id  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) )  ); __s} ) )) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new( base_ptr!(__p, __base) as *mut std_exception  )), ]) } ;
} } ) ;
} Detached_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Detached_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_50: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_22: *mut std_suspend_never = temporary!(
                            __tmp_50 = Detached_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_22),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_51: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_51 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_22)))
                    }
                };
            }
        }
    });
    __object
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Opt_promise_type_Ret {
    pub p: *mut Opt_promise_type,
    pub v: std_optional_int_,
}
impl Opt_promise_type_Ret {
    pub unsafe fn constructor_1(this: *mut Self, p: LvalueRef<Opt_promise_type>) {
        let p = p.as_ptr() as *mut Opt_promise_type;
        (&raw mut (*this).p).write(p);
        std_optional_int_::constructor_1(&raw mut (*this).v);
        (*p).ret = &mut (*this).v as *mut std_optional_int_;
    }
    pub unsafe fn to_std_optional_int_(this: LvalueRef<Self>) -> std_optional_int_ {
        let this = this.as_ptr() as *mut Opt_promise_type_Ret;
        return (*this).v;
    }
}
impl Destructible for Opt_promise_type_Ret {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Opt_promise_type_Ret;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Opt_promise_type {
    pub self_: *mut Opt,
    pub ret: *mut std_optional_int_,
}
impl Opt_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>, __return: *mut Opt_promise_type_Ret) {
        let this = this.as_ptr() as *mut Opt_promise_type;
        Opt_promise_type_Ret::constructor_1(__return, LvalueRef::bind(&mut (*this)));
        return;
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Opt_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Opt_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_value(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_ptr() as *mut Opt_promise_type;
        (*(*this).ret) = {
            let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
            std_optional_int_::constructor_6_1(&raw mut __v, LvalueRef::bind(&mut v));
            __v
        };
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Opt_promise_type;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Opt_promise_type {
    fn default() -> Self {
        unsafe {
            Opt_promise_type {
                self_: std::ptr::null_mut(),
                ret: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Opt {
    pub __base: std_optional_int_,
}
impl Opt {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_int_::constructor_1(&raw mut (*this).__base);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct OptAwait {
    pub o: std_optional_int_,
}
impl OptAwait {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut OptAwait;
        return std_optional_int_::has_value(LvalueRef::bind(&raw const (*this).o));
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut OptAwait;
        std_coroutine_handle_void_::destroy(LvalueRef::bind(&raw const h));
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut OptAwait;
        return *((std_optional_int_::operator_deref_25(LvalueRef::bind(&raw mut (*this).o)))
            .as_ptr() as *mut i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_int_::constructor_1(&raw mut (*this).o);
    }
}
pub unsafe fn operator_co_await_37(mut o: std_optional_int_) -> OptAwait {
    return OptAwait { o: o };
}
pub unsafe fn addopt_38(mut a: std_optional_int_, mut b: std_optional_int_) -> std_optional_int_ {
    let __promise = Box::leak(Box::<Opt_promise_type>::new(<Opt_promise_type>::default()))
        as *mut Opt_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    object!(__coro_gro, Opt_promise_type_Ret, |__coro_gro| {
        Opt_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)), __coro_gro)
    });
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &a;
                let _ = &b;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_52: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_23: *mut std_suspend_never = temporary!(
                            __tmp_52 = Opt_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_23),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_53: std_coroutine_handle_Opt_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std_coroutine_handle_Opt_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_23)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_54: OptAwait = ZeroInitialization::zero_init());temporary!(__tmp_56: OptAwait = ZeroInitialization::zero_init());Opt_promise_type::return_value ( LvalueRef::bind(&raw mut ( * __promise ) ) ,   ( { let __awaiter_24: *mut OptAwait  = temporary!(__tmp_54 =   { let _o: std_optional_int_  = a ; operator_co_await_37 ( _o , ) }   ) ;if !(OptAwait::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_55: std_coroutine_handle_Opt_promise_type_ = ZeroInitialization::zero_init());OptAwait::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_55 = std_coroutine_handle_Opt_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } OptAwait::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , ) } ) + ( { let __awaiter_25: *mut OptAwait  = temporary!(__tmp_56 =   { let _o: std_optional_int_  = b ; operator_co_await_37 ( _o , ) }   ) ;if !(OptAwait::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_57: std_coroutine_handle_Opt_promise_type_ = ZeroInitialization::zero_init());OptAwait::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std_coroutine_handle_Opt_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } OptAwait::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , ) } )   , ) } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Opt_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_58: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_26: *mut std_suspend_never = temporary!(
                            __tmp_58 = Opt_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_26),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_59: std_coroutine_handle_Opt_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_26 ) ) , std_coroutine_handle_Opt_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std_coroutine_handle_Opt_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_26)))
                    }
                };
            }
        }
    });
    return Opt_promise_type_Ret::to_std_optional_int_(LvalueRef::bind(&raw mut __coro_gro));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_60: Generator_int_ = ZeroInitialization::zero_init());
        let __range1: *mut Generator_int_ = temporary!(__tmp_60, iota_32(&raw mut __tmp_60, 1, 5,));
        let mut __begin1: Generator_int__iterator =
            Generator_int_::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: std_default_sentinel_t =
            Generator_int_::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: while !(Generator_int__iterator::operator_eq(
            LvalueRef::bind(&raw const __begin1),
            __end1,
        )) {
            'for_body: {
                let mut i: i32 = *((Generator_int__iterator::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *const i32);
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, i);
            }
            Generator_int__iterator::operator_inc(LvalueRef::bind(&raw mut __begin1));
        }
    }
    let mut a: Node = Node {
        v: 1,
        l: std::ptr::null_mut(),
        r: std::ptr::null_mut(),
    };
    let mut c: Node = Node {
        v: 3,
        l: std::ptr::null_mut(),
        r: std::ptr::null_mut(),
    };
    let mut b: Node = Node {
        v: 2,
        l: (&mut a as *mut Node),
        r: (&mut c as *mut Node),
    };
    {
        temporary!(__tmp_61: Generator_int_ = ZeroInitialization::zero_init());
        let __range1: *mut Generator_int_ =
            temporary!(__tmp_61, walk_33(&raw mut __tmp_61, &mut b as *mut Node,));
        let mut __begin1: Generator_int__iterator =
            Generator_int_::begin(LvalueRef::bind(&raw mut (*__range1)));
        let mut __end1: std_default_sentinel_t =
            Generator_int_::end(LvalueRef::bind(&raw mut (*__range1)));
        'loop_: while !(Generator_int__iterator::operator_eq(
            LvalueRef::bind(&raw const __begin1),
            __end1,
        )) {
            'for_body: {
                let mut i: i32 = *((Generator_int__iterator::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *const i32);
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, i);
            }
            Generator_int__iterator::operator_inc(LvalueRef::bind(&raw mut __begin1));
        }
    }
    libc::puts(c"".as_ptr());
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        {
            temporary!(__tmp_62: Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            let __range1 : *mut Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = { temporary!(__tmp_65: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_64: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_63: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_62,   { temporary!(__tmp_63, Constructor::construct( &raw mut __tmp_63 , ((temporary!(__tmp_64 = CxxInitializerList::new(  temporary!(__tmp_65 = [ std::slice::from_raw_parts( c"x" .as_ptr()  , (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"yy" .as_ptr()  , (0..).take_while(|&i| *(c"yy" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 2) )).bind_parameter_object(),)) ); words_34 ( &raw mut __tmp_62 , ParameterObject::bind(& mut __tmp_63) , ) }   ) } ;
            let mut __begin1 : Generator_std_basic_string_char___iterator = Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
            let mut __end1: std_default_sentinel_t =
                Generator_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                    LvalueRef::bind(&raw mut (*__range1)),
                );
            'loop_: while !(Generator_std_basic_string_char___iterator::operator_eq(
                LvalueRef::bind(&raw const __begin1),
                __end1,
            )) {
                'for_body: {
                    let w: *const Vec<libc::c_char> =
                        &(*((Generator_std_basic_string_char___iterator::operator_deref(
                            LvalueRef::bind(&raw const __begin1),
                        ))
                        .as_ptr() as *const Vec<libc::c_char>));
                    libc::puts((*w).as_ptr());
                }
                Generator_std_basic_string_char___iterator::operator_inc(LvalueRef::bind(
                    &raw mut __begin1,
                ));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::puts(std_exception::what_virtual(LvalueRef::bind(
                    &raw const (*e),
                )));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(s, Scheduler::constructor_1());
    worker_36(LvalueRef::bind(&mut s), 1, 2);
    worker_36(LvalueRef::bind(&mut s), 2, 3);
    worker_36(LvalueRef::bind(&mut s), 3, 1);
    Scheduler::run(LvalueRef::bind(&raw mut s));
    let mut r: std_optional_int_ = {
        temporary!(__tmp_66: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
        addopt_38(
            {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_6_2(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(__tmp_66 = 1)),
                );
                __v
            },
            {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_6_2(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(__tmp_67 = 2)),
                );
                __v
            },
        )
    };
    {
        temporary!(__tmp_68: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            std_optional_int_::has_value(LvalueRef::bind(&raw const r)) as i32,
            {
                temporary!(__tmp_68 = -1_i32);
                std_optional_int_::value_or_34_int(
                    LvalueRef::bind(&raw const r),
                    RvalueRef::bind(&mut __tmp_68),
                )
            },
        )
    };
    {
        temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
        r = addopt_38(
            {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_6_2(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(__tmp_69 = 1)),
                );
                __v
            },
            {
                let mut __v: std_optional_int_ = ZeroInitialization::zero_init();
                std_optional_int_::constructor_2(
                    &raw mut __v,
                    *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_23),
                );
                __v
            },
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        std_optional_int_::has_value(LvalueRef::bind(&raw const r)) as i32,
    );
    let mut g: FnPtr<Generic> = lambda!(
        Generic,
        {
            let s: *mut Scheduler = &mut s;
        },
        |mut x: f64| -> Detached {
            let __promise = Box::leak(Box::<Detached_promise_type>::new(
                <Detached_promise_type>::default(),
            )) as *mut Detached_promise_type;
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
            let __object =
                Detached_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
            ::libcc2rs::coroutine::start(&__frame, {
                async move {
                    unsafe {
                        let _ = &x;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            move || unsafe {
                                {
                                    let __p = __promise;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        });
                        {
                            temporary!(__tmp_70: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_27: *mut std_suspend_never = temporary!(
                                    __tmp_70 = Detached_promise_type::initial_suspend(
                                        LvalueRef::bind(&raw mut (*__promise)),
                                    )
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_27),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_71: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_27 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_71 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_27),
                                ))
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_72: A_35 = ZeroInitialization::zero_init());{ let __awaiter_28: *mut A_35  = temporary!(__tmp_72 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_73: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , ) } } ;
libc:: printf ( c"generic %d %zu\n" .as_ptr() as *const libc::c_char ,     x as i32     ,   0   , ) ;
object!(__decomp_39,  std_tuple_double__int_  , |__decomp_39| { temporary!(__tmp_74: i32 = ZeroInitialization::zero_init());std_tuple_double__int_::constructor_3_1(__decomp_39, LvalueRef::bind(& mut x ), RvalueRef::bind(temporary!(__tmp_74 = 2 ) ))  }); ;
let p : *mut f64 =  (get_4 ( RvalueRef ::bind ( & mut __decomp_39 ) , ) ).as_ptr() as *mut f64   ;
;
let q : *mut i32 =  (get_5 ( RvalueRef ::bind ( & mut __decomp_39 ) , ) ).as_ptr() as *mut i32   ;
;
;
{ temporary!(__tmp_75: A_35 = ZeroInitialization::zero_init());{ let __awaiter_29: *mut A_35  = temporary!(__tmp_75 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_76: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_76 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , ) } } ;
libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     ( * p ) as i32     ,     * q     , ) ;
} Detached_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                                Detached_promise_type::unhandled_exception(LvalueRef::bind(
                                    &raw mut (*__promise),
                                ));
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_77: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_30: *mut std_suspend_never = temporary!(
                                    __tmp_77 = Detached_promise_type::final_suspend(
                                        LvalueRef::bind(&raw mut (*__promise)),
                                    )
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_30),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_78: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_30 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_78 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                        .await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_30),
                                ))
                            }
                        };
                    }
                }
            });
            __object
        },
        |mut x: libc::c_char, mut rest_1: i32, mut rest_2: i32| -> Detached {
            let __promise = Box::leak(Box::<Detached_promise_type>::new(
                <Detached_promise_type>::default(),
            )) as *mut Detached_promise_type;
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
            let __object =
                Detached_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
            ::libcc2rs::coroutine::start(&__frame, {
                async move {
                    unsafe {
                        let _ = &x;
                        let _ = &rest_1;
                        let _ = &rest_2;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            move || unsafe {
                                {
                                    let __p = __promise;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                            }
                        });
                        {
                            temporary!(__tmp_79: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_31: *mut std_suspend_never = temporary!(
                                    __tmp_79 = Detached_promise_type::initial_suspend(
                                        LvalueRef::bind(&raw mut (*__promise)),
                                    )
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_31),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_80: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_31 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_80 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_31),
                                ))
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_81: A_35 = ZeroInitialization::zero_init());{ let __awaiter_32: *mut A_35  = temporary!(__tmp_81 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_82: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_82 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , ) } } ;
libc:: printf ( c"generic %d %zu\n" .as_ptr() as *const libc::c_char ,     x as i32     ,   2   , ) ;
object!(__decomp_40,  std_tuple_char__int_  , |__decomp_40| { temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());std_tuple_char__int_::constructor_3_1(__decomp_40, LvalueRef::bind(& mut x ), RvalueRef::bind(temporary!(__tmp_83 = 2 ) ))  }); ;
let p : *mut libc::c_char =  (get_6 ( RvalueRef ::bind ( & mut __decomp_40 ) , ) ).as_ptr() as *mut libc::c_char   ;
;
let q : *mut i32 =  (get_7 ( RvalueRef ::bind ( & mut __decomp_40 ) , ) ).as_ptr() as *mut i32   ;
;
;
{ temporary!(__tmp_84: A_35 = ZeroInitialization::zero_init());{ let __awaiter_33: *mut A_35  = temporary!(__tmp_84 = Scheduler::next ( LvalueRef::bind(&raw mut ( * s ) ) , ) ) ;if !(A_35::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_85: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());A_35::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_85 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } A_35::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , ) } } ;
libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     ( * p ) as i32     ,     * q     , ) ;
} Detached_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                                Detached_promise_type::unhandled_exception(LvalueRef::bind(
                                    &raw mut (*__promise),
                                ));
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_86: std_suspend_never = ZeroInitialization::zero_init());
                            {
                                let __awaiter_34: *mut std_suspend_never = temporary!(
                                    __tmp_86 = Detached_promise_type::final_suspend(
                                        LvalueRef::bind(&raw mut (*__promise)),
                                    )
                                );
                                if !(std_suspend_never::await_ready(LvalueRef::bind(
                                    &raw const (*__awaiter_34),
                                ))) {
                                    let __await_suspend = {
                                        move || unsafe {
                                            {
                                                temporary!(__tmp_87: std_coroutine_handle_Detached_promise_type_ = ZeroInitialization::zero_init());
                                                std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_34 ) ) , std_coroutine_handle_Detached_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_87 = std_coroutine_handle_Detached_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                        .await;
                                }
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    &raw const (*__awaiter_34),
                                ))
                            }
                        };
                    }
                }
            });
            __object
        }
    );
    g.spec::<fn(f64) -> Detached>(0).call(1.5_f64);
    g.spec::<fn(libc::c_char, i32, i32) -> Detached>(1)
        .call('a' as libc::c_char, 1, 2);
    Scheduler::run(LvalueRef::bind(&raw mut s));
    0
}
pub unsafe fn current_new_handler_41() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_42)));
}
pub unsafe fn get_new_handler_43() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_41()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_42: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_44(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
    {
        throwing___throw_bad_alloc_45();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_45() {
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
pub unsafe fn throwing___throw_bad_array_new_length_46() {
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
pub unsafe fn checked_array_size_21(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std_coroutine_handle_void_>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_46();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std_coroutine_handle_void_>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_45();
    }
    return n;
}
pub unsafe fn throwing_operator_New_47(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_43();
        if (handler).is_none() {
            throwing___throw_bad_alloc_45();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable for std_tuple_char__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_char__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_double__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_double__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_double__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_double__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const nullopt_23);
    std::cell::LazyCell::force(&*&raw const trivial__25);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_26);
}
