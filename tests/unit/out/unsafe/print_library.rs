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
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = container.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).container_).write(container);
    }    pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let mut __tmp_0 = { (*this).container_ };
            let mut __tmp_1 = { *value };
            (*__tmp_0).pop();
            (*__tmp_0).push(__tmp_1);
            (*__tmp_0).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return *this;
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    container_: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ; let value =  value.as_ptr() as *const i32  ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * ( * this ) . container_ ) ) ,   * value   , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ; return   * this   ;
} }
impl IteratorTraits for std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
pub unsafe fn back_inserter_1(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut disable_sized_range_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_mut_ptr()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_26 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec(
                    (*t_).as_mut_ptr().add((*t_).len() - 1),
                ));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_28 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: EmptyObject,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_wchar_t__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                return (*t_).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: EmptyObject,
}
impl std_ranges___access__Data {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_wchar_t__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_wchar_t__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            return (*t_).as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_116 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_wchar_t__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut size_4: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut data_5: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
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
pub unsafe fn operator_eq_6(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_to_chars_result;
    let _a1 = _a1.as_ptr() as *const std_to_chars_result;
    return (((*_a0).ptr) == ((*_a1).ptr)) && (((*_a0).ec) == ((*_a1).ec));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_to_chars_result {
    pub ptr: *mut libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn to_chars_7(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base)) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn to_chars_8(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: u32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0_u32);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0_u32)) {
        __do_while = false;
        let mut digit: i32 = ((value).wrapping_rem(base as u32)) as i32;
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = (value).wrapping_div(base as u32) as u32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_parse_9(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof(s, end);
}
pub unsafe fn __charconv_parse_10(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_parse_11(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_12(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        precision,
        value,
    );
}
pub unsafe fn __charconv_print_13(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 6] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        'L' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libcc2rs::unsafe_va::vsnprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        [(precision).into(), (value).into()].as_ptr(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_decimal {
    pub digits: [libc::c_char; 40],
    pub size: i32,
    pub exponent: i32,
}
pub unsafe fn __charconv_next_14(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        p.prefix_inc();
    }
    'loop_: while (p) != (text) {
        p.prefix_dec();
        if ((*p) as i32) == (('.' as libc::c_char) as i32) {
            continue 'loop_;
        }
        if ((*p) as i32) != (('9' as libc::c_char) as i32) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = '0' as libc::c_char;
    }
    return false;
}
pub unsafe fn __charconv_shortest_15(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexpf(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_12(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_9(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_14(text.as_mut_ptr()))
                    && ((__charconv_parse_9(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_16(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_12(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_10(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_14(text.as_mut_ptr()))
                    && ((__charconv_parse_10(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_17(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_13(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_11(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_14(text.as_mut_ptr()))
                    && ((__charconv_parse_11(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_output {
    pub first: *mut libc::c_char,
    pub last: *mut libc::c_char,
    pub failed: bool,
}
impl std___charconv_output {
    pub unsafe fn put_1(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        if ((*this).first) == ((*this).last) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        'loop_: while ((*s) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), *s);
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.as_ptr() as *const std___charconv_output;
        return std_to_chars_result {
            ptr: if (*this).failed {
                (*this).last
            } else {
                (*this).first
            },
            ec: if (*this).failed {
                std_errc_value_too_large
            } else {
                0_i32
            },
        };
    }
}
pub unsafe fn __charconv_put_special_18(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f32;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_19(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_20(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_exponent_21(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if (exponent) < (0) {
            '-' as libc::c_char
        } else {
            '+' as libc::c_char
        },
    );
    let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_7(
            _first,
            _last,
            if (exponent) < (0) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if (((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64)
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '0' as libc::c_char);
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while (p) != ((end).cast_const()) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_22(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_12(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, (126) + (24))) as u32;
        if (precision) < (6) {
            let mut unit: u32 = (1_u32) << ((4) * ((6) - (precision)));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = (bits).wrapping_sub(rest);
            if ((rest) > ((unit).wrapping_div(2_u32)))
                || (((rest) == ((unit).wrapping_div(2_u32)))
                    && ((((bits).wrapping_div(unit)).wrapping_rem(2_u32)) == (1_u32)))
            {
                bits = (bits).wrapping_add(unit);
            }
        }
        std___charconv_output::put_1(
            LvalueRef::bind(&raw mut (*out)),
            ((('0' as libc::c_char) as u32).wrapping_add((bits) >> (24))) as libc::c_char,
        );
        if (precision) > (0) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '.' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (precision) {
                'for_body: {
                    bits = ((bits) & (16777215_u32)) << (4);
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut (*out)),
                        *c"0123456789abcdef"
                            .as_ptr()
                            .offset(((bits) >> (24)) as isize),
                    );
                }
                i.prefix_inc();
            }
        }
        __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
        return;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_23(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_12(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_24(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if true {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libcc2rs::unsafe_va::vsnprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            [(value as f64).into()].as_ptr(),
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_13(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_21(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_25(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_18(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_22(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_15(value);
    let mut exponent: i32 = if (value) == (0_f32) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_21(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_12(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_26(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_12(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_27(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_19(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_23(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_16(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_21(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_12(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_26(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_12(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_28(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_20(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_24(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_17(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_21(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_13(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..checked_array_size_26(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_13(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
        {
            let __p = text;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_29(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_18(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_22(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_12(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_26(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_12(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_30(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_19(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_23(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_12(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_26(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_12(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_31(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_20(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_24(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_13(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_26(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_13(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_32(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_33(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_25(first, last, value, format, false);
}
pub unsafe fn to_chars_34(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_29(first, last, value, format, precision);
}
pub unsafe fn to_chars_35(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_27(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_36(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_27(first, last, value, format, false);
}
pub unsafe fn to_chars_37(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_30(first, last, value, format, precision);
}
pub unsafe fn to_chars_38(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_28(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_39(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_28(first, last, value, format, false);
}
pub unsafe fn to_chars_40(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_31(first, last, value, format, precision);
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
pub static mut npos_41: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_42(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_43(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_47(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_44(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = 0 as libc::c_char);
                char_traits_eq_44(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
    pub unsafe fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const i32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const i32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_46(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*other.data_.offset((i) as isize));
                        let _b: *const i32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_46(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
impl Default for std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_eq_47(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_31(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_48(
    mut a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_31(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_13_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_49: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_50(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return {
        let _a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_48(_a, _b)
    };
}
pub type anon_51 = usize;
pub const anon_51___local: anon_51 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_62(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_25(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_26(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_28(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if ((*this).capacity_) > (anon_51___local as usize) {
            (*this).capacity_
        } else {
            anon_51___local as usize
        };
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > ((*this).size_) {
            {
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_62 ( LvalueRef::bind(this ) , _n , c , )
            };
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn resize_43(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind(this),
            n,
            0_i32,
        );
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn append_62(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_62(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_98 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(__object) , pos , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_88(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind({
            temporary!(__tmp_4: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            (  { let __object = this ; temporary!(__tmp_3, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12(&raw mut __tmp_3, n , c , LvalueRef::bind(temporary!(__tmp_4 = CxxAllocator::zero_init() ) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86 ( LvalueRef::bind(__object) , pos , LvalueRef ::bind ( & mut __tmp_3 ) , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        });
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_98(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_116(
                LvalueRef::bind(this),
            ))
            .cast_const(),
            pos,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_116 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_115 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_115(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i32
        };
    }
    pub unsafe fn data_116(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i32
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_42(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return Box::leak(
                (0..checked_array_size_52((n).wrapping_add(1_usize)))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_53 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_51___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn __resize_and_overwrite_44_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        mut f: FnPtr<fn(*mut i32, i32) -> i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_43(
            LvalueRef::bind(this),
            n,
        );
        {
            let __object = this;
            let _n: usize = f.call(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this),
                ),
                n as i32,
            ) as usize;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(__object),
                _n,
            )
        };
    }
    pub unsafe fn append_63_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_65_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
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
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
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
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_ptr() as *mut std_length_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.as_ptr() as *const std_length_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_ptr() as *mut std_length_error;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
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
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
            LvalueRef::bind((generic_category_55()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_55()).as_ptr() as *const std_error_category),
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
            LvalueRef::bind((system_category_56()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_56()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_57(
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
            temporary!(__tmp_5: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_5 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_57(LvalueRef::bind(&mut __tmp_5), LvalueRef::bind(condition))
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            let mut __tmp_6 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_6,
                (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            let mut __tmp_7 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_7,
                (0..).take_while(|&i| *(__tmp_7).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_55()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_55() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_58);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_58)).__base);
}
pub unsafe fn system_category_56() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_59);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_59)).__base);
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
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_8,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_8,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_9 = {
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
                                __tmp_10,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_10,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_11 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_12 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_58: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_58),
                ))
            });
            __static
        }
    });
static mut category_59: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_59),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_format_error {
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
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
impl std_format_error {
    unsafe fn delete_virtual(__p: *mut std_format_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_ptr() as *mut std_format_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.as_ptr() as *const std_format_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_ptr() as *mut std_format_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub unsafe fn __throw_format_error_60(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_format_error = Box::leak(Box::new(<std_format_error>::zero_init()));
            std_format_error::constructor_2(__p, what);
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_char_ {
    _M_begin: *const libc::c_char,
    _M_end: *const libc::c_char,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        (&raw mut (*this)._M_begin).write(
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_end).write(std_basic_string_view_char__std_char_traits_char__::end(
            LvalueRef::bind(&raw const format),
        ));
        (&raw mut (*this)._M_next).write(0_usize);
        (&raw mut (*this)._M_indexing).write(0);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const libc::c_char) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_60(
                c"format error: conflicting indexing style in format string".as_ptr(),
            );
        }
        (*this)._M_indexing = indexing;
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_wchar_t_ {
    _M_begin: *const i32,
    _M_end: *const i32,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_wchar_t_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_int__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_int__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_int__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_6_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_int__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_int__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_Box__char_ {
    pub __base: std_formatter_int__char_,
}
impl std_formatter_Box__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Box_>>,
        c: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_Box__char_;
        let b = b.as_ptr() as *const Box_;
        let c =  c.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std_formatter_int__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   ( ( * b ) . v ) * ( 2 )   , LvalueRef ::bind ( c ) , ) ;
    }
}
impl Default for std_formatter_Box__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_Box__char_ {
                __base: <std_formatter_int__char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_Box__wchar_t_ {
    pub __base: std_formatter_int__wchar_t_,
}
impl std_formatter_Box__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( this: LvalueRef<Const<Self>> , b: LvalueRef<Const<Box_ >>, c: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std_formatter_Box__wchar_t_;
        let b = b.as_ptr() as *const Box_;
        let c =  c.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        return std_formatter_int__wchar_t_::format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   ( ( * b ) . v ) * ( 2 )   , LvalueRef ::bind ( c ) , ) ;
    }
}
impl Default for std_formatter_Box__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_Box__wchar_t_ {
                __base: <std_formatter_int__wchar_t_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_int__wchar_t_ {
    pub __base: std___format___integer_formatter_wchar_t___d__,
}
impl std_formatter_int__wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std_formatter_int__wchar_t_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        return std___format___integer_formatter_wchar_t___d__::_M_format_value_6_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_int__wchar_t_ {
    fn default() -> Self {
        unsafe {
            std_formatter_int__wchar_t_ {
                __base: <std___format___integer_formatter_wchar_t___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_bool__char_ {
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_bool__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_char___s__::_M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   value as u32   , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(text, Vec<libc::c_char>, |text| {
            temporary!(__tmp_13: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        &raw const name,
                    ));
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        &raw const name,
                    ));
                temporary!(__tmp_13 = CxxAllocator::zero_init());
                basic_string_construct_61(text, _first, _last, LvalueRef::bind(&mut __tmp_13))
            }
        });
        return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_62 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_char__char_ {
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_char__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   c as u8   , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_unsigned___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_unsigned___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_float__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_float__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_long_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_long_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr()
            as *const std_formatter_std_basic_string_view_char__std_char_traits_char____char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const text ) , ) , std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_const_void_ptr__char_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std_formatter_const_void_ptr__char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"pP".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: *const ::libc::c_void,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_const_void_ptr__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut buffer: [libc::c_char; 18] = [0 as libc::c_char; 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_63(
            end,
            (pointer as u64) as u128,
            16_u32,
            ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32),
        );
        (*(*begin.prefix_dec())) =
            if ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32) {
                'X' as libc::c_char
            } else {
                'x' as libc::c_char
            };
        (*(*begin.prefix_dec())) = '0' as libc::c_char;
        return __write_number_64(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            },
            2_usize,
            true,
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_wchar_t_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_kind : std___format___kind , _M_char : i32 , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__  ; let visitor =  visitor.as_ptr() as *mut FnPtr<Generic>  ; ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call (   ( * this ) . _M_signed as i32   , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call (   ( * this ) . _M_unsigned as u32   , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call (   ( * this ) . _M_signed as i64   , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call (   ( * this ) . _M_unsigned as u64   , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call (   ( * this ) . _M_real as f32   , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const i32 ,) -> usize >(11) .call ( std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_kind : std___format___kind_none , _M_char : 0_i32 , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_wchar_t__std_char_traits_wchar_t__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle >::default() , } } } }
static mut _S_is_string_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
static mut _S_is_string_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;   { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; (   ( * this ) . _M_format   ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) }   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } unsafe fn _S_format_2_struct_Box ( parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, mut object : *const ::libc::c_void , ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ;
;
let mut formatter : std_formatter_Box__char_ = <std_formatter_Box__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_Box__char_::format_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const formatter ) , LvalueRef ::bind ( & ( * ( object as *const Box_ ) ) ) , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind , _M_char : libc::c_char , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_char__std_char_traits_char__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_67 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( ( * this ) . _M_char , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( ( * this ) . _M_signed , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( ( * this ) . _M_unsigned , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   ( * this ) . _M_real as f32   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( ( * this ) . _M_text , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( ( * this ) . _M_pointer , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(&raw const ( * this ) . _M_handle ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
},  _ => {} } ) ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut i32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr2arr ( value : *const [ libc::c_char ; 2] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_double ( value: LvalueRef<f64 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut f64  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { arg . _M_kind = std___format___kind_real ;
arg . _M_real =   * value   ;
} } } } } } return arg ;
} pub unsafe fn _S_make_3_struct_Box ( value: LvalueRef<Box_ >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut Box_  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object =   (value ) as *const ::libc::c_void   ;
( arg . _M_handle . _M_format ) =   Some(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Box as unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,))   ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_char ( value: LvalueRef<libc::c_char >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut libc::c_char  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { arg . _M_kind = std___format___kind_character ;
arg . _M_char =   * value   ;
} } return arg ;
} pub unsafe fn _S_make_3_const_int ( value: LvalueRef<Const<i32 >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *const i32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_struct_Box ( value: LvalueRef<Const<Box_ >>, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *const Box_  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { { { arg . _M_kind = std___format___kind_handle ;
arg . _M_handle . _M_object =   (value ) as *const ::libc::c_void   ;
( arg . _M_handle . _M_format ) =   Some(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::_S_format_2_struct_Box as unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,))   ;
} } } } } } } } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr3arr ( value : *const [ libc::c_char ; 3] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _S_make_3_class_std_basic_string_char_ ( value: LvalueRef<Vec<libc::c_char> >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { { arg . _M_kind = std___format___kind_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, ( (  * value   ).as_mut_ptr() ) .cast_const() ,  (  * value   ).len() - 1  ) ;
__v } ;
} } } } } } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let visitor =  visitor.as_ptr() as *mut FnPtr<Generic>  ; ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(libc::c_char ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call (   ( * this ) . _M_signed as i32   , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call (   ( * this ) . _M_unsigned as u32   , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call (   ( * this ) . _M_signed as i64   , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call (   ( * this ) . _M_unsigned as u64   , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call (   ( * this ) . _M_real as f32   , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const libc::c_char ,) -> usize >(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_bool__char_ = <std_formatter_bool__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_char ( mut value : libc::c_char , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_char__char_ = <std_formatter_char__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter___int128__char_ = <std_formatter___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_unsigned___int128__char_ = <std_formatter_unsigned___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_float__char_ = <std_formatter_float__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_double__char_ = <std_formatter_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_long_double__char_ = <std_formatter_long_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_std_basic_string_view_char__std_char_traits_char____char_ = <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_const_void_ptr__char_ = <std_formatter_const_void_ptr__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : (0 as libc::c_char) , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  1_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_2(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  2_u64 as usize   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; return if   ( i ) < ( ( * this ) . _M_size )   {   * ( * this ) . _M_args . offset ( ( i ) as isize )   } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this =  this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__  ; return if   ( i ) < ( ( * this ) . _M_size )   {   * ( * this ) . _M_args . offset ( ( i ) as isize )   } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_locale : *const libc::c_char , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: *const libc::c_char , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); (&raw mut (*this)._M_locale).write(loc ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ( * this ) . _M_out = it ;
} }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ , _M_out : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ , _M_locale : *const libc::c_char , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ { pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ { let this =  this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ; return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ; return ( * this ) . _M_out ;
} }
pub unsafe fn __unmatched_left_brace_68() {
    __throw_format_error_60(c"format error: unmatched \'{\' in format string".as_ptr());
}
pub unsafe fn __invalid_arg_id_67() {
    __throw_format_error_60(c"format error: invalid arg-id in format string".as_ptr());
}
pub unsafe fn __invalid_spec_69() {
    __throw_format_error_60(c"format error: failed to parse format-spec".as_ptr());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___format___code_point {
    pub value: u32,
    pub size: i32,
}
pub unsafe fn __decode_70(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_char__std_char_traits_char__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if (j)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*text),
                ))) {
                ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const libc::c_char)) as u8) as u32
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        let mut size: i32 = if (first) < (194_u32) {
            1
        } else {
            if (first) < (224_u32) {
                2
            } else {
                if (first) < (240_u32) {
                    3
                } else {
                    if (first) < (245_u32) { 4 } else { 1 }
                }
            }
        };
        if (size) == (1) {
            return std___format___code_point {
                value: if (first) < (128_u32) {
                    first
                } else {
                    65533_u32
                },
                size: 1,
            };
        }
        let mut value: u32 = (first) & (((127) >> (size)) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while (j) < (size) {
                'for_body: {
                    let mut next: u32 = unit.call((i).wrapping_add(j as usize));
                    if ((next) & (192_u32)) != (128_u32) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = ((value) << (6)) | ((next) & (63_u32));
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = ((size) == (2))
            || (((size) == (3))
                && ((value) >= (2048_u32))
                && (((value) < (55296_u32)) || ((value) > (57343_u32))))
            || (((size) == (4)) && ((value) >= (65536_u32)) && ((value) <= (1114111_u32)));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __decode_71(
    mut text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if (j)
                < (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                    &raw const (*text),
                ))) {
                (*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const i32)) as u32
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        return std___format___code_point {
            value: first,
            size: 1,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __append_72(out: LvalueRef<Vec<libc::c_char>>, mut c: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    if ((c) < (128_u32)) || ((::std::mem::size_of::<libc::c_char>()) != (1_usize)) {
        {
            let mut __tmp_14 = { c as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_14);
            (*out).push(0)
        };
    } else if (c) < (2048_u32) {
        {
            let mut __tmp_15 = { ((192_u32) | ((c) >> (6))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_15);
            (*out).push(0)
        };
        {
            let mut __tmp_16 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_16);
            (*out).push(0)
        };
    } else if (c) < (65536_u32) {
        {
            let mut __tmp_17 = { ((224_u32) | ((c) >> (12))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_17);
            (*out).push(0)
        };
        {
            let mut __tmp_18 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_18);
            (*out).push(0)
        };
        {
            let mut __tmp_19 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_19);
            (*out).push(0)
        };
    } else {
        {
            let mut __tmp_20 = { ((240_u32) | ((c) >> (18))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_20);
            (*out).push(0)
        };
        {
            let mut __tmp_21 = { ((128_u32) | (((c) >> (12)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_21);
            (*out).push(0)
        };
        {
            let mut __tmp_22 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_22);
            (*out).push(0)
        };
        {
            let mut __tmp_23 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_23);
            (*out).push(0)
        };
    }
}
pub unsafe fn __append_73(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut c: u32,
) {
    let out = out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    if ((c) < (128_u32)) || ((::std::mem::size_of::<i32>()) != (1_usize)) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            c as i32,
        );
    } else if (c) < (2048_u32) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((192_u32) | ((c) >> (6))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | ((c) & (63_u32))) as i32,
        );
    } else if (c) < (65536_u32) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((224_u32) | ((c) >> (12))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | (((c) >> (6)) & (63_u32))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | ((c) & (63_u32))) as i32,
        );
    } else {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((240_u32) | ((c) >> (18))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | (((c) >> (12)) & (63_u32))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | (((c) >> (6)) & (63_u32))) as i32,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(&raw mut (*out)),
            ((128_u32) | ((c) & (63_u32))) as i32,
        );
    }
}
pub unsafe fn __is_wide_74(mut c: u32) -> bool {
    return ((c) >= (4352_u32))
        && (((c) <= (4447_u32))
            || (((c) >= (8986_u32)) && ((c) <= (8987_u32)))
            || ((c) == (9001_u32))
            || ((c) == (9002_u32))
            || (((c) >= (9193_u32)) && ((c) <= (9196_u32)))
            || ((c) == (9200_u32))
            || ((c) == (9203_u32))
            || (((c) >= (9725_u32)) && ((c) <= (9726_u32)))
            || (((c) >= (9748_u32)) && ((c) <= (9749_u32)))
            || (((c) >= (9800_u32)) && ((c) <= (9811_u32)))
            || ((c) == (9855_u32))
            || ((c) == (9875_u32))
            || ((c) == (9889_u32))
            || (((c) >= (9898_u32)) && ((c) <= (9899_u32)))
            || (((c) >= (9917_u32)) && ((c) <= (9918_u32)))
            || (((c) >= (9924_u32)) && ((c) <= (9925_u32)))
            || ((c) == (9934_u32))
            || ((c) == (9940_u32))
            || ((c) == (9962_u32))
            || (((c) >= (9970_u32)) && ((c) <= (9971_u32)))
            || ((c) == (9973_u32))
            || ((c) == (9978_u32))
            || ((c) == (9981_u32))
            || ((c) == (9989_u32))
            || (((c) >= (9994_u32)) && ((c) <= (9995_u32)))
            || ((c) == (10024_u32))
            || ((c) == (10060_u32))
            || ((c) == (10062_u32))
            || (((c) >= (10067_u32)) && ((c) <= (10069_u32)))
            || ((c) == (10071_u32))
            || (((c) >= (10133_u32)) && ((c) <= (10135_u32)))
            || ((c) == (10160_u32))
            || ((c) == (10175_u32))
            || (((c) >= (11035_u32)) && ((c) <= (11036_u32)))
            || ((c) == (11088_u32))
            || ((c) == (11093_u32))
            || (((c) >= (11904_u32)) && ((c) <= (12350_u32)))
            || (((c) >= (12353_u32)) && ((c) <= (19903_u32)))
            || (((c) >= (19968_u32)) && ((c) <= (42191_u32)))
            || (((c) >= (43360_u32)) && ((c) <= (43391_u32)))
            || (((c) >= (44032_u32)) && ((c) <= (55203_u32)))
            || (((c) >= (63744_u32)) && ((c) <= (64255_u32)))
            || (((c) >= (65040_u32)) && ((c) <= (65049_u32)))
            || (((c) >= (65072_u32)) && ((c) <= (65135_u32)))
            || (((c) >= (65280_u32)) && ((c) <= (65376_u32)))
            || (((c) >= (65504_u32)) && ((c) <= (65510_u32)))
            || (((c) >= (94176_u32)) && ((c) <= (101631_u32)))
            || (((c) >= (110576_u32)) && ((c) <= (111359_u32)))
            || ((c) == (126980_u32))
            || ((c) == (127183_u32))
            || ((c) == (127374_u32))
            || (((c) >= (127377_u32)) && ((c) <= (127386_u32)))
            || (((c) >= (127488_u32)) && ((c) <= (127776_u32)))
            || (((c) >= (127789_u32)) && ((c) <= (127797_u32)))
            || (((c) >= (127799_u32)) && ((c) <= (127868_u32)))
            || (((c) >= (127870_u32)) && ((c) <= (127891_u32)))
            || (((c) >= (127904_u32)) && ((c) <= (127946_u32)))
            || (((c) >= (127951_u32)) && ((c) <= (127955_u32)))
            || (((c) >= (127968_u32)) && ((c) <= (127984_u32)))
            || ((c) == (127988_u32))
            || (((c) >= (127992_u32)) && ((c) <= (128062_u32)))
            || ((c) == (128064_u32))
            || (((c) >= (128066_u32)) && ((c) <= (128252_u32)))
            || (((c) >= (128255_u32)) && ((c) <= (128317_u32)))
            || (((c) >= (128331_u32)) && ((c) <= (128334_u32)))
            || (((c) >= (128336_u32)) && ((c) <= (128359_u32)))
            || ((c) == (128378_u32))
            || (((c) >= (128405_u32)) && ((c) <= (128406_u32)))
            || ((c) == (128420_u32))
            || (((c) >= (128507_u32)) && ((c) <= (128591_u32)))
            || (((c) >= (128640_u32)) && ((c) <= (128709_u32)))
            || ((c) == (128716_u32))
            || (((c) >= (128720_u32)) && ((c) <= (128722_u32)))
            || (((c) >= (128725_u32)) && ((c) <= (128727_u32)))
            || (((c) >= (128732_u32)) && ((c) <= (128735_u32)))
            || (((c) >= (128747_u32)) && ((c) <= (128748_u32)))
            || (((c) >= (128756_u32)) && ((c) <= (128764_u32)))
            || (((c) >= (128992_u32)) && ((c) <= (129003_u32)))
            || ((c) == (129008_u32))
            || (((c) >= (129292_u32)) && ((c) <= (129338_u32)))
            || (((c) >= (129340_u32)) && ((c) <= (129349_u32)))
            || (((c) >= (129351_u32)) && ((c) <= (129535_u32)))
            || (((c) >= (129648_u32)) && ((c) <= (129791_u32)))
            || (((c) >= (131072_u32)) && ((c) <= (196605_u32)))
            || (((c) >= (196608_u32)) && ((c) <= (262141_u32))));
}
pub unsafe fn __extends_grapheme_75(mut c: u32) -> bool {
    return ((c) >= (768_u32))
        && (((c) <= (879_u32))
            || (((c) >= (1155_u32)) && ((c) <= (1161_u32)))
            || (((c) >= (1425_u32)) && ((c) <= (1469_u32)))
            || ((c) == (1471_u32))
            || ((c) == (1473_u32))
            || ((c) == (1474_u32))
            || ((c) == (1476_u32))
            || ((c) == (1477_u32))
            || ((c) == (1479_u32))
            || (((c) >= (1552_u32)) && ((c) <= (1562_u32)))
            || (((c) >= (1611_u32)) && ((c) <= (1631_u32)))
            || ((c) == (1648_u32))
            || (((c) >= (1750_u32)) && ((c) <= (1756_u32)))
            || (((c) >= (1759_u32)) && ((c) <= (1764_u32)))
            || (((c) >= (2304_u32)) && ((c) <= (2307_u32)))
            || (((c) >= (2362_u32)) && ((c) <= (2364_u32)))
            || (((c) >= (2366_u32)) && ((c) <= (2383_u32)))
            || ((c) == (3633_u32))
            || (((c) >= (3636_u32)) && ((c) <= (3642_u32)))
            || (((c) >= (3655_u32)) && ((c) <= (3662_u32)))
            || (((c) >= (4448_u32)) && ((c) <= (4607_u32)))
            || (((c) >= (6832_u32)) && ((c) <= (6862_u32)))
            || (((c) >= (7616_u32)) && ((c) <= (7679_u32)))
            || ((c) == (8204_u32))
            || ((c) == (8205_u32))
            || (((c) >= (8400_u32)) && ((c) <= (8432_u32)))
            || (((c) >= (12330_u32)) && ((c) <= (12335_u32)))
            || ((c) == (12441_u32))
            || ((c) == (12442_u32))
            || (((c) >= (65024_u32)) && ((c) <= (65039_u32)))
            || (((c) >= (65056_u32)) && ((c) <= (65071_u32)))
            || (((c) >= (127995_u32)) && ((c) <= (127999_u32)))
            || (((c) >= (917536_u32)) && ((c) <= (917631_u32)))
            || (((c) >= (917760_u32)) && ((c) <= (917999_u32))));
}
pub unsafe fn __truncate_76(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while (i)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const (*text),
        )))
    {
        let mut c: std___format___code_point = __decode_70(*text, i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_75(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if __is_wide_74(c.value) { 2 } else { 1 } as usize;
            if (added) > ((limit).wrapping_sub(width)) {
                (*text) = std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const (*text)),
                    0_usize,
                    i,
                );
                break;
            }
            width = (width).wrapping_add(added);
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value) == (8205_u32);
        i = (i).wrapping_add(c.size as usize);
    }
    return width;
}
pub unsafe fn __pad_77(out: LvalueRef<Vec<libc::c_char>>, mut n: usize, mut fill: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (n) != (0_usize) {
        'for_body: {
            __append_72(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __pad_78(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut n: usize,
    mut fill: u32,
) {
    let out = out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    'loop_: while (n) != (0_usize) {
        'for_body: {
            __append_73(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __int_from_arg_79(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg =  arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ;
    return {
        temporary!(__tmp_24: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*arg);
            temporary!(__tmp_24 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u32 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_i64 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u64 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_67 ( ) ;
} __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_24 ) , )
        }
    };
}
pub unsafe fn __int_from_arg_80(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ >>,
) -> usize {
    let arg =  arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__  ;
    return {
        temporary!(__tmp_25: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*arg);
            temporary!(__tmp_25 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u32 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_i64 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u64 )   { return   value as usize   ;
} } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const i32 , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t____wchar_t___handle , | -> usize { ;
;
{ { } } __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_67 ( ) ;
} __throw_format_error_60 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_25 ) , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec {
    pub fill: u32,
    pub align: libc::c_char,
    pub sign: libc::c_char,
    pub alternate: bool,
    pub zero: bool,
    pub localized: bool,
    pub width_is_arg: bool,
    pub has_width: bool,
    pub precision_is_arg: bool,
    pub has_precision: bool,
    pub width: usize,
    pub precision: usize,
    pub type_: libc::c_char,
}
impl std___format___spec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_26: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                {
                    temporary!(__tmp_26 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_79(LvalueRef::bind(&mut __tmp_26))
                }
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        return {
            temporary!(__tmp_27: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                {
                    temporary!(__tmp_27 = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_80(LvalueRef::bind(&mut __tmp_27))
                }
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_28: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                {
                    temporary!(__tmp_28 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_79(LvalueRef::bind(&mut __tmp_28))
                }
            } else {
                (*this).precision
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        unsafe {
            std___format___spec {
                fill: ((' ' as libc::c_char) as u32),
                align: (0 as libc::c_char),
                sign: (0 as libc::c_char),
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn __is_digit_81(mut c: libc::c_char) -> bool {
    return ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec_parser_char_ {
    pub context: *mut std_basic_format_parse_context_char_,
    pub first: *const libc::c_char,
    pub last: *const libc::c_char,
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        (&raw mut (*this).context).write(context);
        (&raw mut (*this).first).write(std_basic_format_parse_context_char_::begin(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).last).write(std_basic_format_parse_context_char_::end(LvalueRef::bind(
            &raw const (*context),
        )));
        (&raw mut (*this).spec).write(<std___format___spec>::default());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___format___spec_parser_char_;
        return (((*this).first) == ((*this).last))
            || (((*(*this).first) as i32) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) == (('<' as libc::c_char) as i32))
            || ((c as i32) == (('>' as libc::c_char) as i32))
            || ((c as i32) == (('^' as libc::c_char) as i32))
        {
            c as libc::c_char
        } else {
            '\0' as libc::c_char
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) == (('{' as libc::c_char) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                (*this).first,
                (*this).last
            )
        );
        let mut c: std___format___code_point = __decode_70(text, 0_usize);
        let mut size: usize = c.size as usize;
        if ((size)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if std___format___spec_parser_char_::to_align(*(*this).first) != 0 {
            (*this).spec.align = std___format___spec_parser_char_::to_align(*(*this).first);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (!(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))))
            && ((((*(*this).first) as i32) == (('+' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == (('-' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = (*(*this).first) as libc::c_char;
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_81(*(*this).first)) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                );
                if (value) > (65535_usize) {
                    __throw_format_error_60(
                        c"format error: invalid width or precision in format-spec".as_ptr(),
                    );
                }
            }
            (*this).first.prefix_inc();
        }
        return value;
    }
    pub unsafe fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let value = value.as_ptr() as *mut usize;
        let is_arg = is_arg.as_ptr() as *mut bool;
        if ((*this).first) == ((*this).last) {
            return false;
        }
        if __is_digit_81(*(*this).first) {
            (*value) = std___format___spec_parser_char_::integer(LvalueRef::bind(this));
            return true;
        }
        if ((*(*this).first) as i32) != (('{' as libc::c_char) as i32) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if ((*this).first) == ((*this).last) {
            __unmatched_left_brace_68();
        }
        if ((*(*this).first) as i32) == (('}' as libc::c_char) as i32) {
            (*value) = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_char_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || (((*(*this).first) as i32) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_67();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_81(*(*this).first))) {
            __invalid_arg_id_67();
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_81(*(*this).first)) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                    );
                    if (id) > (65535_usize) {
                        __invalid_arg_id_67();
                    }
                }
                (*this).first.prefix_inc();
            }
        }
        std_basic_format_parse_context_char_::check_arg_id(
            LvalueRef::bind(&raw mut (*(*this).context)),
            id,
        );
        return id;
    }
    pub unsafe fn width(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            __throw_format_error_60(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = {
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        };
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if !(std___format___spec_parser_char_::flag(LvalueRef::bind(this), '.' as libc::c_char)) {
            return;
        }
        if !({
            let _value: *mut usize = &mut (*this).spec.precision;
            let _is_arg: *mut bool = &mut (*this).spec.precision_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        }) {
            __throw_format_error_60(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while ((*types) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if ((*(*this).first) as i32) == ((*types) as i32) {
                    (*this).spec.type_ = *types;
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_69();
        }
    }
}
pub unsafe fn __write_padded_82(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: libc::c_char,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if (width) <= (text_width) {
        {
            let mut __begin0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char = *__begin0;
                {
                    temporary!(__tmp_29: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_29 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as libc::c_char) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as libc::c_char) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let mut padded: Vec<libc::c_char> = vec![0];
    let _dtor_padded = DestroyGuard::new(&raw mut padded);
    __pad_77(LvalueRef::bind(&mut padded), before, fill);
    basic_string_append_83(LvalueRef::bind(&mut padded), LvalueRef::bind(&text));
    __pad_77(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr().add((padded).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char);
            {
                temporary!(__tmp_30: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_30 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}pub unsafe fn __write_padded_84 ( mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , mut text_width : usize , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, mut align : libc::c_char , mut fill : u32 , ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if (width) <= (text_width) {
        {
            let mut __begin0: *const i32 =
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const i32 =
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: i32 = *__begin0;
                {
                    temporary!(__tmp_31: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_31 = std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as libc::c_char) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as libc::c_char) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    object!(
        padded,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    __pad_78(LvalueRef::bind(&mut padded), before, fill);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_65_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(&raw mut padded ) , LvalueRef ::bind ( & text ) , ) ;
    __pad_78(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25(
                LvalueRef::bind(&raw mut padded),
            );
        let mut __end0: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                LvalueRef::bind(&raw mut padded),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: i32 = *__begin0;
            {
                temporary!(__tmp_32: std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_32 = std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}
pub unsafe fn __write_number_64(
    mut number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_33: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const number,
                ));
            let _last: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const number,
                ));
            temporary!(__tmp_33 = CxxAllocator::zero_init());
            basic_string_construct_61(text, _first, _last, LvalueRef::bind(&mut __tmp_33))
        }
    });
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if (width) > ((text).len() - 1) {
            {
                let _self_: *mut Vec<libc::c_char> = &mut text;
                let _n: usize = (width).wrapping_sub((text).len() - 1);
                throwing_basic_string_insert_85(
                    LvalueRef::bind(_self_),
                    prefix,
                    _n,
                    ('0' as libc::c_char) as libc::c_char,
                )
            };
        }
    }
    return {
        let _text: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_62(LvalueRef::bind(&text));
        let _text_width: usize = (text).len() - 1;
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if (*spec).align != 0 {
            (*spec).align
        } else {
            '>' as libc::c_char
        };
        let _fill: u32 = if (*spec).align != 0 {
            (*spec).fill
        } else {
            32 as u32
        };
        __write_padded_82(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    };
}pub unsafe fn __write_number_86 ( mut number : std_basic_string_view_char__std_char_traits_char__ , mut prefix : usize , mut pads_with_zeros : bool , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, spec: LvalueRef<Const<std___format___spec >>, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    object!(
        text,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |text| {
            temporary!(__tmp_34: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_13_1(text, std_basic_string_view_char__std_char_traits_char__::begin ( LvalueRef::bind(&raw const number ) , ) , std_basic_string_view_char__std_char_traits_char__::end ( LvalueRef::bind(&raw const number ) , ) , LvalueRef::bind(temporary!(__tmp_34 = CxxAllocator::zero_init() ) ))
        }
    );
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_wchar_t_____wchar_t_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if (width)
            > (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            ))
        {
            {
                let __object = &raw mut text;
                let _n: usize  = ( width ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_88 ( LvalueRef::bind(__object) , prefix , _n ,   ( '0' as libc::c_char ) as i32   , )
            };
        }
    }
    return {
        let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const text ) , ) ;
        let _text_width: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if (*spec).align != 0 {
            (*spec).align
        } else {
            '>' as libc::c_char
        };
        let _fill: u32 = if (*spec).align != 0 {
            (*spec).fill
        } else {
            32 as u32
        };
        __write_padded_84(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    };
}
pub unsafe fn __append_escaped_87(
    out: LvalueRef<Vec<libc::c_char>>,
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
    mut c: std___format___code_point,
    mut quote: libc::c_char,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    let mut escape: FnPtr<fn(libc::c_char)> = lambda!(
        {
            let out: *mut Vec<libc::c_char> = out;
        },
        |mut letter: libc::c_char| {
            {
                (*out).pop();
                (*out).push(('\\' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
            {
                let mut __tmp_35 = { letter as libc::c_char };
                (*out).pop();
                (*out).push(__tmp_35);
                (*out).push(0)
            };
        }
    );
    let mut number: FnPtr<fn(libc::c_char, u32)> = lambda!(
        {
            let escape: *mut FnPtr<fn(libc::c_char)> = &mut escape;
            let out: *mut Vec<libc::c_char> = out;
        },
        |mut letter: libc::c_char, mut value: u32| {
            (*escape).call(letter);
            {
                (*out).pop();
                (*out).push(('{' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
            let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
            let mut end: *mut libc::c_char = ({
                let _first: *mut libc::c_char = digits.as_mut_ptr();
                let _last: *mut libc::c_char = digits.as_mut_ptr().offset((8) as isize);
                to_chars_8(_first, _last, value, 16)
            })
            .ptr;
            {
                let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
                'loop_: while (p) != ((end).cast_const()) {
                    'for_body: {
                        {
                            let mut __tmp_36 = { (*p) as libc::c_char };
                            (*out).pop();
                            (*out).push(__tmp_36);
                            (*out).push(0)
                        };
                    }
                    p.prefix_inc();
                }
            }
            {
                (*out).pop();
                (*out).push(('}' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
        }
    );
    if (c.value) == (('\t' as libc::c_char) as u32) {
        escape.call('t' as libc::c_char);
    } else if (c.value) == (('\n' as libc::c_char) as u32) {
        escape.call('n' as libc::c_char);
    } else if (c.value) == (('\r' as libc::c_char) as u32) {
        escape.call('r' as libc::c_char);
    } else if ((c.value) == (('\\' as libc::c_char) as u32)) || ((c.value) == (quote as u32)) {
        escape.call(c.value as libc::c_char);
    } else if ((c.value) == (65533_u32))
        && (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            != ((-17 as libc::c_char) as i32))
        && (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            != ((-3 as libc::c_char) as i32))
    {
        {
            let mut j: i32 = 0;
            'loop_: while (j) < (c.size) {
                'for_body: {
                    number.call(
                        'x' as libc::c_char,
                        ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(&raw const text),
                            (i).wrapping_add(j as usize),
                        ))
                        .as_ptr() as *const libc::c_char)) as u8) as u32,
                    );
                }
                j.prefix_inc();
            }
        }
    } else if ((c.value) < (32_u32))
        || (((c.value) >= (127_u32)) && ((c.value) <= (160_u32)))
        || ((c.value) == (173_u32))
        || (((c.value) >= (8192_u32)) && ((c.value) <= (8207_u32)))
        || (((c.value) >= (8232_u32)) && ((c.value) <= (8239_u32)))
        || (((c.value) >= (8287_u32)) && ((c.value) <= (8303_u32)))
        || ((c.value) == (12288_u32))
        || ((c.value) == (65279_u32))
        || (((c.value) >= (55296_u32)) && ((c.value) <= (63743_u32)))
        || (((i) == (0_usize)) && (__extends_grapheme_75(c.value)))
    {
        number.call('u' as libc::c_char, c.value);
    } else {
        __append_72(LvalueRef::bind(out), c.value);
    }
}
pub unsafe fn __append_escaped_88(
    out: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut i: usize,
    mut c: std___format___code_point,
    mut quote: libc::c_char,
) {
    let out = out.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let mut escape: FnPtr<fn(libc::c_char)> = lambda!(
        {
            let out : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = out ;
        },
        |mut letter: libc::c_char| {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                ('\\' as libc::c_char) as i32,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                letter as i32,
            );
        }
    );
    let mut number: FnPtr<fn(libc::c_char, u32)> = lambda!(
        {
            let escape: *mut FnPtr<fn(libc::c_char)> = &mut escape;
            let out : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = out ;
        },
        |mut letter: libc::c_char, mut value: u32| {
            (*escape).call(letter);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                ('{' as libc::c_char) as i32,
            );
            let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
            let mut end: *mut libc::c_char = ({
                let _first: *mut libc::c_char = digits.as_mut_ptr();
                let _last: *mut libc::c_char = digits.as_mut_ptr().offset((8) as isize);
                to_chars_8(_first, _last, value, 16)
            })
            .ptr;
            {
                let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
                'loop_: while (p) != ((end).cast_const()) {
                    'for_body: {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * out ) ) ,   ( * p ) as i32   , ) ;
                    }
                    p.prefix_inc();
                }
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*out)),
                ('}' as libc::c_char) as i32,
            );
        }
    );
    if (c.value) == (('\t' as libc::c_char) as u32) {
        escape.call('t' as libc::c_char);
    } else if (c.value) == (('\n' as libc::c_char) as u32) {
        escape.call('n' as libc::c_char);
    } else if (c.value) == (('\r' as libc::c_char) as u32) {
        escape.call('r' as libc::c_char);
    } else if ((c.value) == (('\\' as libc::c_char) as u32)) || ((c.value) == (quote as u32)) {
        escape.call(c.value as libc::c_char);
    } else if ((c.value) == (65533_u32))
        && ((*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const i32))
            != (239_i32))
        && ((*((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const i32))
            != (65533_i32))
    {
        {
            let mut j: i32 = 0;
            'loop_: while (j) < (c.size) {
                'for_body: {
                    number .call (   'x' as libc::c_char   ,   ( * ((std_basic_string_view_wchar_t__std_char_traits_wchar_t__ :: operator_index ( LvalueRef::bind(&raw const text ) , ( i ) . wrapping_add (   j as usize   ) , ) ).as_ptr() as *const i32 ) ) as u32   , ) ;
                }
                j.prefix_inc();
            }
        }
    } else if ((c.value) < (32_u32))
        || (((c.value) >= (127_u32)) && ((c.value) <= (160_u32)))
        || ((c.value) == (173_u32))
        || (((c.value) >= (8192_u32)) && ((c.value) <= (8207_u32)))
        || (((c.value) >= (8232_u32)) && ((c.value) <= (8239_u32)))
        || (((c.value) >= (8287_u32)) && ((c.value) <= (8303_u32)))
        || ((c.value) == (12288_u32))
        || ((c.value) == (65279_u32))
        || (((c.value) >= (55296_u32)) && ((c.value) <= (63743_u32)))
        || (((i) == (0_usize)) && (__extends_grapheme_75(c.value)))
    {
        number.call('u' as libc::c_char, c.value);
    } else {
        __append_73(LvalueRef::bind(out), c.value);
    }
}
pub unsafe fn __escape_89(
    __return: *mut Vec<libc::c_char>,
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut quote: libc::c_char,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    {
        (out).pop();
        (out).push(quote as libc::c_char);
        (out).push(0)
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            )))
        {
            let mut c: std___format___code_point = __decode_70(text, i);
            __append_escaped_87(LvalueRef::bind(&mut out), text, i, c, quote);
            i = (i).wrapping_add(c.size as usize);
        }
    }
    {
        (out).pop();
        (out).push(quote as libc::c_char);
        (out).push(0)
    };
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn __escape_90(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut quote: libc::c_char,
) {
    let out: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
        __return
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        __return,
    );
    let _returned_out = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
        LvalueRef::bind(&raw mut (*out)),
        quote as i32,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                &raw const text,
            )))
        {
            let mut c: std___format___code_point = __decode_71(text, i);
            __append_escaped_88(LvalueRef::bind(out), text, i, c, quote);
            i = (i).wrapping_add(c.size as usize);
        }
    }
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
        LvalueRef::bind(&raw mut (*out)),
        quote as i32,
    );
    _returned_out.release();
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___string_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___string_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"s?".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_89(
                escaped,
                text,
                '\"' as libc::c_char,
            ));
            return std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_62 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }
    unsafe fn _M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_76(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    -1_i32 as usize
                },
            );
        }
        return {
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_82(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub unsafe fn __write_digits_63(
    mut end: *mut libc::c_char,
    mut value: u128,
    mut base: u32,
    mut upper: bool,
) -> *mut libc::c_char {
    let mut digit: FnPtr<fn(u32) -> libc::c_char> = lambda!(
        {
            let upper: *mut bool = &mut upper;
        },
        |mut n: u32| -> libc::c_char {
            return if (n) < (10_u32) {
                (('0' as libc::c_char) as u32).wrapping_add(n)
            } else {
                (((if *upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as libc::c_char;
        }
    );
    'loop_: while (value) > ((<u64>::MAX) as u128) {
        (*(*end.prefix_dec())) = digit.call(((value).wrapping_rem(base as u128)) as u32);
        value = (value).wrapping_div(base as u128);
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || ((rest) != (0_u64)) {
        __do_while = false;
        (*(*end.prefix_dec())) = digit.call(((rest).wrapping_rem(base as u64)) as u32);
        rest = (rest).wrapping_div(base as u64);
    }
    return end;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___d__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('d' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'd' as libc::c_char;
        }
        {}
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_82(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_89(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_62 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_60(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___d__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_63(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_64(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_i128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
    pub unsafe fn _M_format_value_6_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_wchar_t___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_wchar_t___d__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut text : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        return {
            let _text: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = text;
            let _text_width: usize = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_84(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut c : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(
                escaped,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |escaped| __escape_90(
                    escaped,
                    {
                        let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                            ZeroInitialization::zero_init();
                        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                            &raw mut __v,
                            (&raw mut c as *mut i32).cast_const(),
                            1_usize,
                        );
                        __v
                    },
                    '\'' as libc::c_char,
                )
            );
            return std___format___integer_formatter_wchar_t___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_wchar_t___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, (   &raw mut c as *mut i32   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut negative : bool , mut value : u128 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<i32>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_60(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: i32 = value as i32;
            return std___format___integer_formatter_wchar_t___d__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , if negative { - c } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_63(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_86(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }    pub unsafe fn _M_format_value_6_int_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( this: LvalueRef<Const<Self>> , mut value : i32 , context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_ >, ) -> std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___{
        let this = this.as_ptr() as *const std___format___integer_formatter_wchar_t___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____wchar_t_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_wchar_t___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_wchar_t___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_wchar_t___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_wchar_t___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___s__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('s' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 's' as libc::c_char;
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_60(
                if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_82(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_89(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_62 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_60(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___s__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_63(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_64(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u32);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___s__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___c__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___c__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('c' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'c' as libc::c_char;
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_60(
                if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_82(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_89(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_62 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_60(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_63(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_64(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___c__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___float_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___float_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            ((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char
        } else {
            (*this)._M_spec.type_
        };
    }
    unsafe fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<libc::c_char>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let text = text.as_ptr() as *mut Vec<libc::c_char>;
        let mut exponent: usize = {
            let mut __tmp_37 = {
                if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                    == (('a' as libc::c_char) as i32)
                {
                    'p' as libc::c_char
                } else {
                    'e' as libc::c_char
                }
            };
            (*text).find_chars(&[__tmp_37], 0_usize)
        };
        if (exponent) == (usize::MAX) {
            exponent = {
                let mut __tmp_38 = {
                    if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                        == (('a' as libc::c_char) as i32)
                    {
                        'P' as libc::c_char
                    } else {
                        'E' as libc::c_char
                    }
                };
                (*text).find_chars(&[__tmp_38], 0_usize)
            };
        }
        if (exponent) == (usize::MAX) {
            exponent = (*text).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i) < (exponent) {
                'for_body: {
                    if ((&mut (*text))[i] as i32) == (('.' as libc::c_char) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[i] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add(significant as usize);
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let mut added: Vec<libc::c_char> = vec![0];
        let _dtor_added = DestroyGuard::new(&raw mut added);
        if !(point) {
            {
                (added).pop();
                (added).push('.' as libc::c_char);
                (added).push(0)
            };
        }
        if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32)
        {
            'loop_: while (digits) < (precision) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push('0' as libc::c_char);
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        throwing_basic_string_insert_91(LvalueRef::bind(text), exponent, LvalueRef::bind(&added));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_39: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_39,
                            Constructor::construct(
                                &raw mut __tmp_39,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_92(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_39),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_64(
            basic_string_convert_62(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_40: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_40,
                            Constructor::construct(
                                &raw mut __tmp_40,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_92(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_40),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_64(
            basic_string_convert_62(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_41: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_41,
                            Constructor::construct(
                                &raw mut __tmp_41,
                                ((&mut (RandomAccessIterator::Vec((text).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_92(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_41),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_64(
            basic_string_convert_62(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    unsafe fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_93(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_34(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_33(begin, end, value, format)
                        } else {
                            to_chars_32(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_93(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_93(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_37(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_36(begin, end, value, format)
                        } else {
                            to_chars_35(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_93(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    throwing_basic_string_resize_93(LvalueRef::bind(&mut text), size);
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_40(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_39(begin, end, value, format)
                        } else {
                            to_chars_38(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        throwing_basic_string_resize_93(
                            LvalueRef::bind(&mut text),
                            (((result.ptr as usize)
                                .wrapping_sub(begin as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize,
                        );
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 2] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 2] , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }pub unsafe fn make_format_args_94 ( args : *const [ libc::c_char ; 3] , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr3arr ( args , ) , ] , } ;
}pub unsafe fn make_format_args_95 ( args: LvalueRef<i32 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_96 ( args: LvalueRef<Vec<libc::c_char> >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_class_std_basic_string_char_ ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_97 ( args_0: LvalueRef<i32 >, args_1 : *const [ libc::c_char ; 2] , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( args_1 , ) , ] , } ;
}pub unsafe fn make_format_args_98 ( args: LvalueRef<f64 >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *mut f64;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_double ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_99 ( args_0: LvalueRef<Box_ >, args_1: LvalueRef<libc::c_char >, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut Box_;
    let args_1 = args_1.as_ptr() as *mut libc::c_char;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_struct_Box ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_char ( LvalueRef ::bind ( args_1 ) , ) , ] , } ;
}pub unsafe fn make_format_args_100 ( args: LvalueRef<Const<i32 >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *const i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_int ( LvalueRef ::bind ( args ) , ) , ] , } ;
}pub unsafe fn make_format_args_101 ( args: LvalueRef<Const<Box_ >>, ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_{
    let args = args.as_ptr() as *const Box_;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_struct_Box ( LvalueRef ::bind ( args ) , ) , ] , } ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___runtime_string_char_ {
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        unsafe {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub unsafe fn __format_to_102(
    out: LvalueRef<Vec<libc::c_char>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: *const libc::c_char,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1(args , back_inserter_1 ( LvalueRef ::bind ( out ) , ) , loc ));
    'loop_: while (std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
        != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse)))
    {
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse));
        let mut c: libc::c_char = *it;
        if ((c as i32) != (('{' as libc::c_char) as i32))
            && ((c as i32) != (('}' as libc::c_char) as i32))
        {
            {
                let mut __tmp_42 = { c };
                (*out).pop();
                (*out).push(__tmp_42);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        it.prefix_inc();
        if ((it) != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            && (((*it) as i32) == (c as i32))
        {
            {
                let mut __tmp_43 = { c };
                (*out).pop();
                (*out).push(__tmp_43);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if (c as i32) == (('}' as libc::c_char) as i32) {
            __throw_format_error_60(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_44: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            (std_basic_string_view_char__std_char_traits_char__::find_47(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_44,
                        std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                            &raw mut __tmp_44,
                            it,
                            std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                '}' as libc::c_char,
                0_usize,
            )) == (18446744073709551615 as usize)
        } {
            __unmatched_left_brace_68();
        }
        let mut id: usize = 0_usize;
        if (((*it) as i32) == (('}' as libc::c_char) as i32))
            || (((*it) as i32) == ((':' as libc::c_char) as i32))
        {
            id = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(&raw mut parse));
        } else {
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(&mut parse))
            );
            id = std___format___spec_parser_char_::arg_id(LvalueRef::bind(&raw mut parser));
            it = parser.first;
            if ((it)
                == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
                || ((((*it) as i32) != (('}' as libc::c_char) as i32))
                    && (((*it) as i32) != ((':' as libc::c_char) as i32)))
            {
                __invalid_arg_id_67();
            }
        }
        if ((*it) as i32) == ((':' as libc::c_char) as i32) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_45: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            {
                let __object = & ( * (temporary!(__tmp_45 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            }
        };
        if ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            || (((*std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
                as i32)
                != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_68();
        }
        ({
            let __object = &raw mut parse;
            let _it: *const libc::c_char =
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(__object), _it)
        });
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 8]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, text: *const [libc::c_char; 7]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_3(this: *mut Self, text: *const [libc::c_char; 5]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn constructor_1_4(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__int_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 9]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            this.as_ptr() as *const std_basic_format_string_char__int__const_char__ref_arr2arr_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 4]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__double_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__double_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__double_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__Box__char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 7]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__Box__char_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__Box__char_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__Box__char_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_int_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 5]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_int_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_int_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__const_int_ref_;
        return (*this)._M_text;
    }
}
impl std_basic_format_string_char__const_Box_ref_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 5]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__const_Box_ref_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__const_Box_ref_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_format_string_char__const_Box_ref_;
        return (*this)._M_text;
    }
}
pub unsafe fn vformat_103(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    __format_to_102(LvalueRef::bind(&mut out), format, args, std::ptr::null());
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn format_104(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__const_int_ref_,
    args: LvalueRef<Const<i32>>,
) {
    let args = args.as_ptr() as *const i32;
    {
        temporary!(__tmp_46: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_103(
            __return,
            std_basic_format_string_char__const_int_ref_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_46 = make_format_args_100 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn format_105(
    __return: *mut Vec<libc::c_char>,
    mut format: std_basic_format_string_char__const_Box_ref_,
    args: LvalueRef<Const<Box_>>,
) {
    let args = args.as_ptr() as *const Box_;
    {
        temporary!(__tmp_47: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_103(
            __return,
            std_basic_format_string_char__const_Box_ref_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_47 = make_format_args_101 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    };
    return;
}
pub unsafe fn __print_106(
    mut stream: *mut ::libc::FILE,
    mut text: std_basic_string_view_char__std_char_traits_char__,
) {
    if (c_fwrite(
        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(&raw const text))
            as *const ::libc::c_void,
        1_usize,
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(&raw const text)),
        stream,
    )) != (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const text,
    ))) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_1(__p, {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(
                        &raw mut __v,
                        libc::EIO,
                        LvalueRef::bind(
                            (generic_category_55()).as_ptr() as *const std_error_category
                        ),
                    );
                    __v
                });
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
pub unsafe fn vprint_unicode_107(
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    {
        temporary!(__tmp_48: Vec<libc::c_char> = ZeroInitialization::zero_init());
        __print_106(
            c_stdout(),
            basic_string_convert_62(LvalueRef::bind(temporary!(
                __tmp_48,
                vformat_103(&raw mut __tmp_48, format, args,)
            ))),
        )
    };
}
pub unsafe fn print_108(
    mut stream: *mut ::libc::FILE,
    mut format: std_basic_format_string_char__double_,
    args: RvalueRef<f64>,
) {
    let args = args.as_ptr() as *mut f64;
    {
        temporary!(__tmp_50: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
        __print_106(
            stream,
            basic_string_convert_62(LvalueRef::bind(temporary!(
                __tmp_49,
                vformat_103(
                    &raw mut __tmp_49,
                    std_basic_format_string_char__double_::get(LvalueRef::bind(&raw const format),),
                    {
                        let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                        std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_50 = make_format_args_98 ( LvalueRef ::bind ( args ) , ) ) )) ;
                        __v
                    },
                )
            ))),
        )
    };
}
pub unsafe fn print_109(mut format: std_basic_format_string_char__int_, args: RvalueRef<i32>) {
    let args = args.as_ptr() as *mut i32;
    {
        temporary!(__tmp_52: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
        __print_106(
            c_stdout(),
            basic_string_convert_62(LvalueRef::bind(temporary!(
                __tmp_51,
                vformat_103(
                    &raw mut __tmp_51,
                    std_basic_format_string_char__int_::get(LvalueRef::bind(&raw const format),),
                    {
                        let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                        std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_52 = make_format_args_95 ( LvalueRef ::bind ( args ) , ) ) )) ;
                        __v
                    },
                )
            ))),
        )
    };
}
pub unsafe fn println_110(
    mut stream: *mut ::libc::FILE,
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    {
        temporary!(__tmp_54: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
        __print_106(
            stream,
            basic_string_convert_62(LvalueRef::bind(temporary!(
                __tmp_53 = {
                    let mut __s = {
                        let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                        vformat_103(
                            &raw mut __v,
                            std_basic_format_string_char__int_::get(LvalueRef::bind(
                                &raw const format,
                            )),
                            {
                                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_54 = make_format_args_95 ( LvalueRef ::bind ( args ) , ) ) )) ;
                                __v
                            },
                        );
                        __v
                    };
                    __s.append_chars(&['\n' as libc::c_char]);
                    __s
                }
            ))),
        )
    };
}
pub unsafe fn println_111(
    mut format: std_basic_format_string_char__int__const_char__ref_arr2arr_,
    args_1: RvalueRef<i32>,
    args_2: *const [libc::c_char; 2],
) {
    let args_1 = args_1.as_ptr() as *mut i32;
    {
        temporary!(__tmp_56: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: Vec<libc::c_char> = ZeroInitialization::zero_init());
        __print_106(
            c_stdout(),
            basic_string_convert_62(LvalueRef::bind(temporary!(
                __tmp_55 = {
                    let mut __s = {
                        let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                        vformat_103(
                            &raw mut __v,
                            std_basic_format_string_char__int__const_char__ref_arr2arr_::get(
                                LvalueRef::bind(&raw const format),
                            ),
                            {
                                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_56 = make_format_args_97 ( LvalueRef ::bind ( args_1 ) , args_2 , ) ) )) ;
                                __v
                            },
                        );
                        __v
                    };
                    __s.append_chars(&['\n' as libc::c_char]);
                    __s
                }
            ))),
        )
    };
}
pub unsafe fn println_112() {
    __print_106(c_stdout(), {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut __v,
            c"\n".as_ptr(),
        );
        __v
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_ {
    pub v: i32,
}
pub unsafe fn show_113(__return: *mut Vec<libc::c_char>, t: LvalueRef<Const<i32>>) {
    let t = t.as_ptr() as *const i32;
    format_104(
        __return,
        {
            let mut __v: std_basic_format_string_char__const_int_ref_ =
                ZeroInitialization::zero_init();
            std_basic_format_string_char__const_int_ref_::constructor_1_1(
                &raw mut __v,
                &std::mem::transmute(*b"<{}>\0"),
            );
            __v
        },
        LvalueRef::bind(t),
    );
    return;
}
pub unsafe fn show_114(__return: *mut Vec<libc::c_char>, t: LvalueRef<Const<Box_>>) {
    let t = t.as_ptr() as *const Box_;
    format_105(
        __return,
        {
            let mut __v: std_basic_format_string_char__const_Box_ref_ =
                ZeroInitialization::zero_init();
            std_basic_format_string_char__const_Box_ref_::constructor_1_1(
                &raw mut __v,
                &std::mem::transmute(*b"<{}>\0"),
            );
            __v
        },
        LvalueRef::bind(t),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct No {
    __empty: EmptyObject,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_57 = 1);
            print_109(
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"a {} b\n\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_57),
            )
        }
    };
    {
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_58 = 2);
            println_111(
                {
                    let mut __v: std_basic_format_string_char__int__const_char__ref_arr2arr_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__const_char__ref_arr2arr_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:>4}|{}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_58),
                &std::mem::transmute(*b"x\0"),
            )
        }
    };
    println_112();
    {
        temporary!(__tmp_59: f64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_59 = 3.5_f64);
            print_108(
                c_stdout(),
                {
                    let mut __v: std_basic_format_string_char__double_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__double_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}\n\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_59),
            )
        }
    };
    {
        temporary!(__tmp_60: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_60 = 1);
            println_110(
                c_stderr(),
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_2(
                        &raw mut __v,
                        &std::mem::transmute(*b"err {}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_60),
            )
        }
    };
    {
        temporary!(__tmp_61: Box_ = ZeroInitialization::zero_init());
        temporary!(__tmp_62: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_61 = Box_ { v: 21 });
            temporary!(__tmp_62 = 'c' as libc::c_char);
            print_115(
                LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                {
                    let mut __v: std_basic_format_string_char__Box__char_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__Box__char_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{} {}\n\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_61),
                RvalueRef::bind(&mut __tmp_62),
            )
        }
    };
    {
        temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_63 = 255);
            println_116(
                LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_3(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:x}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_63),
            )
        }
    };
    println_117(LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())));
    let mut os: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_os = DestroyGuard::new(&raw mut os);
    {
        temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_64 = 42);
            print_118(
                LvalueRef::bind(&mut os),
                {
                    let mut __v: std_basic_format_string_char__int_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int_::constructor_1_4(
                        &raw mut __v,
                        &std::mem::transmute(*b"{:05}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_64),
            )
        }
    };
    {
        temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: Box_ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match ({
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        &(*temporary!(__tmp_67 = bytes_to_string((os).contents().to_vec()))),
                    ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_66,) => {
                    (*__tmp_66).put_str(&string_bytes(
                        &(*temporary!(__tmp_68, {
                            temporary!(__tmp_69 = 5);
                            show_113(&raw mut __tmp_68, LvalueRef::bind(&mut __tmp_69))
                        })),
                    ));
                    &raw mut (*__tmp_66)
                }
            } as *mut Stream,)
            {
                (__tmp_65,) => {
                    (*__tmp_65).put_str(&string_bytes(
                        &(*temporary!(__tmp_70, {
                            temporary!(__tmp_71 = Box_ { v: 4 });
                            show_114(&raw mut __tmp_70, LvalueRef::bind(&mut __tmp_71))
                        })),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_72: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vprint_unicode_107(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"{}\n".as_ptr(),
                );
                __v
            },
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_72 = make_format_args_94 ( & std::mem::transmute(*b"vp\0") , ) ) )) ;
                __v
            },
        )
    };
    let mut i: i32 = 9;
    {
        temporary!(__tmp_73: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vprint_unicode_119(
            LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"{}\n".as_ptr(),
                );
                __v
            },
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_73 = make_format_args_95 ( LvalueRef ::bind ( & mut i ) , ) ) )) ;
                __v
            },
        )
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(false);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(true);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(true);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).endl();
        }
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        let mut f: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"{:d}".as_ptr(),
            (0..)
                .take_while(|&i| *(c"{:d}".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec();
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"x".as_ptr(),
            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_s = DestroyGuard::new(&raw mut s);
        {
            temporary!(__tmp_75: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
            temporary!(__tmp_74: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &(*temporary!(__tmp_74, vformat_103 ( &raw mut __tmp_74 , basic_string_convert_62 ( LvalueRef ::bind ( & f ) , ) , { let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init(); std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_75 = make_format_args_96 ( LvalueRef ::bind ( & mut s ) , ) ) )) ;
__v } , ) ) )  ));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                {
                    {
                        let mut __tmp_76 =
                            { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                        (*libcc2rs::cout_unsafe()).put_c_str((__tmp_76) as *const libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe())
                            .put_c_str((c"\n".as_ptr()) as *const libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn vprint_unicode_119(
    stream: LvalueRef<Stream>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let stream = stream.as_ptr() as *mut Stream;
    object!(text, Vec<libc::c_char>, |text| vformat_103(
        text, format, args,
    ));
    {
        let mut __tmp_77 = { ((text).as_mut_ptr()).cast_const() };
        (*stream).write_bytes(::std::slice::from_raw_parts(
            (__tmp_77) as *const u8,
            (((text).len() - 1) as i64) as usize,
        ));
    };
}
pub unsafe fn print_118(
    stream: LvalueRef<Stream>,
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let args = args.as_ptr() as *mut i32;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_78: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_103(
            text,
            std_basic_format_string_char__int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_78 = make_format_args_95 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    });
    {
        let mut __tmp_79 = { ((text).as_mut_ptr()).cast_const() };
        (*stream).write_bytes(::std::slice::from_raw_parts(
            (__tmp_79) as *const u8,
            (((text).len() - 1) as i64) as usize,
        ));
    };
}
pub unsafe fn print_115(
    stream: LvalueRef<Stream>,
    mut format: std_basic_format_string_char__Box__char_,
    args_2: RvalueRef<Box_>,
    args_3: RvalueRef<libc::c_char>,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let args_2 = args_2.as_ptr() as *mut Box_;
    let args_3 = args_3.as_ptr() as *mut libc::c_char;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_80: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vformat_103(
            text,
            std_basic_format_string_char__Box__char_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_80 = make_format_args_99 ( LvalueRef ::bind ( args_2 ) , LvalueRef ::bind ( args_3 ) , ) ) )) ;
                __v
            },
        )
    });
    {
        let mut __tmp_81 = { ((text).as_mut_ptr()).cast_const() };
        (*stream).write_bytes(::std::slice::from_raw_parts(
            (__tmp_81) as *const u8,
            (((text).len() - 1) as i64) as usize,
        ));
    };
}
pub unsafe fn println_116(
    stream: LvalueRef<Stream>,
    mut format: std_basic_format_string_char__int_,
    args: RvalueRef<i32>,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let args = args.as_ptr() as *mut i32;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_82: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___1_ = ZeroInitialization::zero_init());
        vformat_103(
            text,
            std_basic_format_string_char__int_::get(LvalueRef::bind(&raw const format)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_82 = make_format_args_95 ( LvalueRef ::bind ( args ) , ) ) )) ;
                __v
            },
        )
    });
    {
        (text).pop();
        (text).push('\n' as libc::c_char);
        (text).push(0)
    };
    {
        let mut __tmp_83 = { ((text).as_mut_ptr()).cast_const() };
        (*stream).write_bytes(::std::slice::from_raw_parts(
            (__tmp_83) as *const u8,
            (((text).len() - 1) as i64) as usize,
        ));
    };
}
pub unsafe fn println_117(stream: LvalueRef<Stream>) {
    let stream = stream.as_ptr() as *mut Stream;
    {
        (*stream).write_bytes(&[('\n' as libc::c_char) as u8]);
    };
}
pub unsafe fn throwing___throw_length_error_53(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_length_error = Box::leak(Box::new(<std_length_error>::zero_init()));
            std_length_error::constructor_2(__p, what);
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_42(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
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
pub unsafe fn throwing___throw_bad_alloc_120() {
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
pub unsafe fn throwing___throw_bad_array_new_length_121() {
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
pub unsafe fn checked_array_size_26(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_121();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<libc::c_char>() as u64)) >> (47)) != (0_u64)
    {
        throwing___throw_bad_alloc_120();
    }
    return n;
}
pub unsafe fn checked_array_size_52(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_121();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_120();
    }
    return n;
}
pub unsafe fn basic_string_construct_61(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_84 = { *first };
                (string).pop();
                (string).push(__tmp_84);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_max_size_122(_a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub unsafe fn basic_string_insert_123(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_86: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_85: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_85, {
                temporary!(__tmp_86 = CxxAllocator::zero_init());
                throwing_basic_string_construct_124(
                    &raw mut __tmp_85,
                    n,
                    c,
                    LvalueRef::bind(&mut __tmp_86),
                )
            });
            throwing_basic_string_insert_91(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_85),
            )
        })
        .as_ptr() as *mut Vec<libc::c_char>
    });
}
pub unsafe fn basic_string_insert_92(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_88: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_88 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_87,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_87).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_89: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_89 = vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_91(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_89),
            )
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_convert_62(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn basic_string_append_83(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_90 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_91 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_90, __tmp_91).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_44(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_43(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_46(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn check_position_125(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_93: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_94: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_92: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_42(
                (*temporary!(
                    __tmp_92 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __tmp2 = std::slice::from_raw_parts(
                                                c"basic_string::".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec();
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                name,
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": __pos (which is ".as_ptr(),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_93 = u64::format_into(
                                                pos as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") > this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_94 = u64::format_into(
                                        ((*self_).len() - 1) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_insert_91(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    check_position_125(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars(pos, (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn throwing_basic_string_insert_85(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    check_position_125(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind(
        (basic_string_insert_123(LvalueRef::bind(self_), pos, n, c)).as_ptr()
            as *mut Vec<libc::c_char>,
    );
}
pub unsafe fn check_memory_of_string_126(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_120();
    }
}
pub unsafe fn throwing_basic_string_construct_124(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_53(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_126(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn throwing_basic_string_resize_93(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_122(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_53(c"basic_string::_M_replace_aux".as_ptr());
    }
    check_memory_of_string_126(n);
    {
        let mut __tmp_95 = { n };
        (*self_).pop();
        (*self_).resize((__tmp_95) as usize, 0);
        (*self_).push(0)
    };
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_2);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_3);
    std::cell::LazyCell::force(&*&raw const size_4);
    std::cell::LazyCell::force(&*&raw const data_5);
    std::cell::LazyCell::force(&*&raw const npos_41);
    std::cell::LazyCell::force(&*&raw const npos_49);
    std::cell::LazyCell::force(&*&raw const _S_is_string_65);
    std::cell::LazyCell::force(&*&raw const _S_is_string_66);
}
