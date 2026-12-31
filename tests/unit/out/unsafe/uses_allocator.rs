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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_alloc,
                    __base
                ) as *const std_bad_alloc),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_alloc), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_alloc {
    unsafe fn upcast(__p: *mut std_bad_alloc) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_alloc {
        (derived_ptr!(__p, std_bad_alloc, __base) as *mut std_bad_alloc)
    }
}
impl Polymorphic for std_bad_alloc {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_alloc) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = (this.as_ptr() as *mut std_bad_alloc);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_alloc);
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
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
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_array_new_length,
                    __base.__base
                ) as *const std_bad_array_new_length),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std_bad_array_new_length),
                __base.__base
            ) as *const std_exception),
        ))
    }
}
impl Upcast<std_bad_alloc> for std_bad_array_new_length {
    unsafe fn upcast(__p: *mut std_bad_array_new_length) -> *mut std_bad_alloc {
        (base_ptr!(__p, __base) as *mut std_bad_alloc)
    }
}
impl Downcast<std_bad_array_new_length> for std_bad_alloc {
    unsafe fn downcast(__p: *mut std_bad_alloc) -> *mut std_bad_array_new_length {
        (derived_ptr!(__p, std_bad_array_new_length, __base) as *mut std_bad_array_new_length)
    }
}
impl Upcast<std_exception> for std_bad_array_new_length {
    unsafe fn upcast(__p: *mut std_bad_array_new_length) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_bad_array_new_length> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_array_new_length {
        (derived_ptr!(__p, std_bad_array_new_length, __base.__base)
            as *mut std_bad_array_new_length)
    }
}
impl Polymorphic for std_bad_array_new_length {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_array_new_length) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = (this.as_ptr() as *mut std_bad_array_new_length);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_array_new_length);
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_array_new_length);
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_array_new_length);
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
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
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: u8,
}
pub static mut piecewise_construct_0: libcc2rs::LazyStatic<std_piecewise_construct_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_piecewise_construct_t>::default() });
pub unsafe fn __invoke_1(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: RvalueRef<std_allocator_arg_t>,
    args_2: LvalueRef<Const<CxxAllocator<i32>>>,
    args_3: RvalueRef<i32>,
) -> *mut T {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut std_allocator_arg_t);
    let args_2 = (args_2.as_ptr() as *const CxxAllocator<i32>);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return (*f)
            .spec::<fn(
                RvalueRef<std_allocator_arg_t>,
                LvalueRef<Const<CxxAllocator<i32>>>,
                RvalueRef<i32>,
            ) -> *mut T>(0)
            .call(
                RvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
pub static mut allocator_arg_2: libcc2rs::LazyStatic<std_allocator_arg_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_allocator_arg_t>::default() });
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_4_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<CxxAllocator<i32> >>, first: RvalueRef<i32 >, rest: *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const CxxAllocator<i32> ); let first = (first.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), rest ) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_allocator_int__int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_4_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<CxxAllocator<i32> >>, first: *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const CxxAllocator<i32> ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___::make_1_class_std_allocator_int__const_char__ref_arr2arr ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , first , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * _a0 ) . element ), vec![0]) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref_> for std___cpp2rust_tuple_elements_1_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int_refref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_1_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_refref_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_refref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__char_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_1__char_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_);
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut libc::c_char,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_refref_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__char_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__char_refref_)
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl
    std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std_allocator_arg_t>>,
        rest_2: LvalueRef<Const<CxxAllocator<i32>>>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *const std_allocator_arg_t);
        let rest_2 = (rest_2.as_ptr() as *const CxxAllocator<i32>);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    pub __base: std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
    pub element: std_allocator_arg_t,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) -> *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ ) -> *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base) as *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2__int_refref_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) -> *mut std___cpp2rust_tuple_elements_2__int_refref_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__int_refref_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_2__int_refref_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__int_refref_ ) -> *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) } }
impl
    std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ );
        std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<CxxAllocator<i32>>>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *const CxxAllocator<i32>);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_2__int_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    pub __base: std___cpp2rust_tuple_elements_2__int_refref_,
    pub element: *const CxxAllocator<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_refref_>
    for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__int_refref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__int_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>
    for std___cpp2rust_tuple_elements_2__int_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
            __base
        )
            as *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
            __base.__base
        )
            as *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_)
    }
}
impl std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_);
        std___cpp2rust_tuple_elements_2__int_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__int_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_2__int_refref_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__int_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__int_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__int_refref_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__int_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__int_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_2__int_refref_)
    }
}
impl std___cpp2rust_tuple_elements_2__int_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_3_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<std_piecewise_construct_t >>, rest_2: RvalueRef<std_tuple_int_refref_ >, rest_3: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = (first.as_ptr() as *const std_piecewise_construct_t ); let rest_2 = (rest_2.as_ptr() as *mut std_tuple_int_refref_ ); let rest_3 = (rest_3.as_ptr() as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ); std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest_2 ), RvalueRef::bind(rest_3 )) ;
(&raw mut (*this).element).write(( * first ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub __base : std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , pub element : std_piecewise_construct_t , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base) as *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ); std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std_tuple_int_refref_ >, rest: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = (first.as_ptr() as *mut std_tuple_int_refref_ ); let rest = (rest.as_ptr() as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ); std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
std_tuple_int_refref_::constructor_5(&raw mut (*this).element, RvalueRef::bind(first )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub __base : std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , pub element : std_tuple_int_refref_ , }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base) as *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base.__base) as *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ); std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
std_tuple_int_refref_::constructor_5(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = (first.as_ptr() as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(&raw mut (*this).element, RvalueRef::bind(first )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__
{
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ) } }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
impl std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i32>,
        rest_3: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *const CxxAllocator<i32>);
        std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_)
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base) as *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_)
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ )
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ );
        std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *const CxxAllocator<i32>);
        std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    pub __base: std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
            __base
        )
            as *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
            __base.__base
        )
            as *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = (first.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: *const CxxAllocator<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_)
    }
}
impl std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {}
impl std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<*const libc::c_char>>,
    ) {
        let first = (first.as_ptr() as *const *const libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: *const libc::c_char,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__const_char_ptr_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr_>
    for std___cpp2rust_tuple_elements_1_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__const_char_ptr_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__const_char_ptr_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__const_char_ptr_)
    }
}
impl std___cpp2rust_tuple_elements_0__const_char_ptr_ {}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(&raw mut (*this).__base, tag , LvalueRef::bind(allocator )) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( allocator ) , ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_2(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<i32 >, rest_3: *const [ libc::c_char ; 4] , rest_4: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut i32 ); let rest_4 = (rest_4.as_ptr() as *mut std_tuple_const_char_ptr_ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), rest_3 , RvalueRef::bind(rest_4 )) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char__int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_3(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<i32 >, rest_3: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, rest_4: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut i32 ); let rest_3 = (rest_3.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let rest_4 = (rest_4.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), RvalueRef::bind(rest_3 ), RvalueRef::bind(rest_4 )) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char__int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(&raw mut (*this).__base, tag , LvalueRef::bind(allocator )) ;
std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char_ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_2(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: *const [ libc::c_char ; 4] , rest: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let rest = (rest.as_ptr() as *mut std_tuple_const_char_ptr_ ); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), RvalueRef::bind(rest )) ;
std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__const_char__ref_arr4arr ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , first , ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_3(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, rest: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let rest = (rest.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), RvalueRef::bind(rest )) ;
std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub __base : std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , pub element : std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base.__base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(&raw mut (*this).element, LvalueRef::bind(& ( * _a0 ) . element )) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char_ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , ) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut std_tuple_const_char_ptr_ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_const_char_ptr_ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_3(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub __base : std___cpp2rust_tuple_elements_3_ , pub element : std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4(&raw mut (*this).element, LvalueRef::bind(& ( * _a0 ) . element )) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_3_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char_ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , ) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<*const libc::c_char >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut *const libc::c_char ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__const_char_ptr ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_3(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let first = (first.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_1_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_1_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1_ ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(&raw mut (*this).element, LvalueRef::bind(& ( * _a0 ) . element )) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<i32 >, rest: *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let first = (first.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_1(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), rest ) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_2(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<i32 >, rest: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let first = (first.as_ptr() as *mut i32 ); let rest = (rest.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(&raw mut (*this).__base, tag , LvalueRef::bind(allocator ), RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write(std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).element).write(( * _a0 ) . element ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr2arr ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , first , ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let first = (first.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).element , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_6(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(&raw mut (*this).element, LvalueRef::bind(& ( * _a0 ) . element )) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(&raw mut (*this).element, RvalueRef::bind(& mut ( * _a0 ) . element )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl
    std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn make_1_class_std_allocator_int__const_char__ref_arr2arr(
        __return: *mut Vec<libc::c_char>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        args: *const [libc::c_char; 2],
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        {
            {
                __return.write({
                    let mut __tmp_0 = { (*args).as_ptr() };
                    std::slice::from_raw_parts(
                        (__tmp_0),
                        (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                });
                return;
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
pub struct std___cpp2rust_tuple_element_int_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_element_int_ {
    pub unsafe fn make_1_class_std_allocator_int__int(
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    __empty: u8,
}
impl std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_const_char_ptr_ ( __return: *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let args = (args.as_ptr() as *mut std_tuple_const_char_ptr_ ); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_1(__return, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(allocator ), RvalueRef::bind(args )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __return: *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let args = (args.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_2(__return, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(allocator ), RvalueRef::bind(args )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char_ ( __return: *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_10_3(__return, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(allocator )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__const_char_ptr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<*const libc::c_char >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let args = (args.as_ptr() as *mut *const libc::c_char ); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) , LvalueRef::bind(allocator )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__const_char__ref_arr4arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args : *const [ libc::c_char ; 4] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(allocator )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return, RvalueRef::bind(args ), LvalueRef::bind(allocator )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char_ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(__return, LvalueRef::bind(allocator )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr2arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); { { { temporary!(__tmp_1: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(temporary!(__tmp_1, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_1, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_2: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return, RvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_2, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_2, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub static mut value_3: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 1 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >,
) -> LvalueRef<std_allocator_arg_t> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_refref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__int_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_piecewise_construct_t> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_tuple_int_refref_> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_12(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
    >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ );
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr_>,
) -> LvalueRef<*const libc::c_char> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_char_ptr_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<
    std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_22(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<libc::c_char> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_24(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> LvalueRef<
    Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef::bind(&(*elements).element);
}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        values_2: RvalueRef<i32>,
        values_3: *const [libc::c_char; 2],
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        let values_2 = (values_2.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(&raw mut (*this).__elements, tag , LvalueRef::bind(allocator ), RvalueRef::bind(values_2 ), values_3 ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = (values.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_refref_);
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<libc::c_char>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__char_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_refref__char_refref_);
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Const<std_allocator_arg_t>>,
        values_1: LvalueRef<Const<CxxAllocator<i32>>>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *const std_allocator_arg_t);
        let values_1 = (values_1.as_ptr() as *const CxxAllocator<i32>);
        let values_2 = (values_2.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 ), RvalueRef::bind(values_2 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ { pub __elements : std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ , }
impl std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
        std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_3_1(this: *mut Self, values_0: LvalueRef<Const<std_piecewise_construct_t >>, values_1: RvalueRef<std_tuple_int_refref_ >, values_2: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let values_0 = (values_0.as_ptr() as *const std_piecewise_construct_t ); let values_1 = (values_1.as_ptr() as *mut std_tuple_int_refref_ ); let values_2 = (values_2.as_ptr() as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ); std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), RvalueRef::bind(values_1 ), RvalueRef::bind(values_2 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub __elements : std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , }
impl std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ ); std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
} }
impl std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
        values_2: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *const CxxAllocator<i32>);
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 ), LvalueRef::bind(values_2 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
}
impl std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub unsafe fn constructor_10_3(
        this: *mut Self,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_3_1(&raw mut (*this).__elements, tag , LvalueRef::bind(allocator )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub unsafe fn constructor_14_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_const_char_ptr_>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        let other = (other.as_ptr() as *mut std_tuple_const_char_ptr_);
        std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_4(this, LvalueRef::bind(allocator ), RvalueRef::bind(other ), <std___cpp2rust_indices_0_ >::default() ) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub unsafe fn constructor_14_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_5(this, LvalueRef::bind(allocator ), RvalueRef::bind(other ), <std___cpp2rust_indices_0_ >::default() ) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    unsafe fn constructor_18_4(
        this: *mut Self,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_const_char_ptr_>,
        mut _a2: std___cpp2rust_indices_0_,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        let other = (other.as_ptr() as *mut std_tuple_const_char_ptr_);
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(&raw mut (*this).__elements, <std_allocator_arg_t >::default() , LvalueRef::bind(allocator ), RvalueRef::bind(((__cpp2rust_element_15 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut *const libc::c_char ) )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    unsafe fn constructor_18_5(
        this: *mut Self,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
        mut _a2: std___cpp2rust_indices_0_,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_3(&raw mut (*this).__elements, <std_allocator_arg_t >::default() , LvalueRef::bind(allocator ), RvalueRef::bind(((__cpp2rust_element_18 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(&raw mut (*this).__elements, LvalueRef::bind(& ( * _a0 ) . __elements )) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
    unsafe fn __assign_28_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        let other = (other.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        ({
            let _other: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = ((__cpp2rust_element_24 ( LvalueRef ::bind ( & ( * other ) . __elements ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ;
            assign!(( * ((__cpp2rust_element_18 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )  = *_other)
        });
    }
    unsafe fn __assign_moved_29_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        ({
            let _other: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = ((__cpp2rust_element_18 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ;
            assign!(( * ((__cpp2rust_element_18 ( LvalueRef ::bind ( & mut ( * this ) . __elements ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )  = RvalueRef(*_other))
        });
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let other = (other.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::__assign_28_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = (this.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let other = (other.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::__assign_moved_29_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_10_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(&raw mut (*this).__elements, tag , LvalueRef::bind(allocator )) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_12_2(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, values_2: RvalueRef<i32 >, values_3: *const [ libc::c_char ; 4] , values_4: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let values_2 = (values_2.as_ptr() as *mut i32 ); let values_4 = (values_4.as_ptr() as *mut std_tuple_const_char_ptr_ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(&raw mut (*this).__elements, tag , LvalueRef::bind(allocator ), RvalueRef::bind(values_2 ), values_3 , RvalueRef::bind(values_4 )) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_14_3(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_18_4(this, LvalueRef::bind(allocator ), RvalueRef::bind(other ), <std___cpp2rust_indices_0__1__2_ >::default() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn constructor_18_4(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, mut _a2: std___cpp2rust_indices_0__1__2_ , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_ ); let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(&raw mut (*this).__elements, <std_allocator_arg_t >::default() , LvalueRef::bind(allocator ), RvalueRef::bind(((__cpp2rust_element_19 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut i32 ) ), RvalueRef::bind(((__cpp2rust_element_16 ( LvalueRef ::bind ( & mut ( * other ) . __elements . __base ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ), RvalueRef::bind(((__cpp2rust_element_17 ( LvalueRef ::bind ( & mut ( * other ) . __elements . __base . __base ) , ) ).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(&raw mut (*this).__elements, LvalueRef::bind(& ( * _a0 ) . __elements )) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
} }
impl std_tuple_const_char_ptr_ {
    pub unsafe fn constructor_2_1(this: *mut Self, values: LvalueRef<Const<*const libc::c_char>>) {
        let values = (values.as_ptr() as *const *const libc::c_char);
        std___cpp2rust_tuple_elements_0__const_char_ptr_::constructor_2_1(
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_const_char_ptr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__const_char_ptr_,
}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_12_1(this: *mut Self, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, values_2: RvalueRef<i32 >, values_3: *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let values_2 = (values_2.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_1(&raw mut (*this).__elements, tag , LvalueRef::bind(allocator ), RvalueRef::bind(values_2 ), values_3 ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_14_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_3(this, LvalueRef::bind(allocator ), RvalueRef::bind(other ), <std___cpp2rust_indices_0__1_ >::default() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn constructor_18_3(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, mut _a2: std___cpp2rust_indices_0__1_ , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(&raw mut (*this).__elements, <std_allocator_arg_t >::default() , LvalueRef::bind(allocator ), RvalueRef::bind(((__cpp2rust_element_23 ( LvalueRef ::bind ( & mut ( * other ) . __elements ) , ) ).as_ptr() as *mut i32 ) ), RvalueRef::bind(((__cpp2rust_element_20 ( LvalueRef ::bind ( & mut ( * other ) . __elements . __base ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(&raw mut (*this).__elements, LvalueRef::bind(& ( * _a0 ) . __elements )) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
} }
pub unsafe fn get_25(
    t: LvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr()
        as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___);
    return LvalueRef::bind(
        ((__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_26(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<std_allocator_arg_t> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_allocator_arg_t),
    );
}
pub unsafe fn get_27(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *const CxxAllocator<i32>),
    );
}
pub unsafe fn get_28(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_29(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_11(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_30(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = (t.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef ::bind ( ((__cpp2rust_element_16 ( LvalueRef ::bind ( & mut ( * t ) . __elements . __base ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
}
pub unsafe fn get_31(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<
    std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
> {
    let t = (t.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef ::bind ( ((__cpp2rust_element_17 ( LvalueRef ::bind ( & mut ( * t ) . __elements . __base . __base ) , ) ).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ) ;
}
pub unsafe fn get_32(
    t: LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = (t.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef ::bind ( ((__cpp2rust_element_18 ( LvalueRef ::bind ( & mut ( * t ) . __elements ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
}
pub unsafe fn get_33(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_19(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_34(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = (t.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef ::bind ( ((__cpp2rust_element_20 ( LvalueRef ::bind ( & mut ( * t ) . __elements . __base ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
}
pub unsafe fn get_35(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__char_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_21(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_36(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<libc::c_char> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__char_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_22(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut libc::c_char),
    );
}
pub unsafe fn get_37(
    t: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> LvalueRef<
    Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
> {
    let t = (t.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return LvalueRef ::bind ( ((__cpp2rust_element_24 ( LvalueRef ::bind ( & ( * t ) . __elements ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
}
pub unsafe fn get_38(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> RvalueRef<std_allocator_arg_t> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return RvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_allocator_arg_t),
    );
}
pub unsafe fn get_39(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *const CxxAllocator<i32>),
    );
}
pub unsafe fn get_40(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> RvalueRef<i32> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return RvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_41(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_piecewise_construct_t> {
    let t = (t.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return RvalueRef::bind(
        ((__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_piecewise_construct_t),
    );
}
pub unsafe fn get_42(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_tuple_int_refref_> {
    let t = (t.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return RvalueRef::bind(
        ((__cpp2rust_element_9(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std_tuple_int_refref_),
    );
}
pub unsafe fn get_43(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> {
    let t = (t.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    return RvalueRef::bind(
        ((__cpp2rust_element_10(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_),
    );
}
pub unsafe fn get_44(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
    return RvalueRef::bind(
        ((__cpp2rust_element_12(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_45(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
    return RvalueRef::bind(
        ((__cpp2rust_element_13(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_46(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *const CxxAllocator<i32>),
    );
}pub unsafe fn make_tuple_47 ( values_0: LvalueRef<Const<std_piecewise_construct_t >>, values_1: RvalueRef<std_tuple_int_refref_ >, values_2: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) -> std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__{
    let values_0 = (values_0.as_ptr() as *const std_piecewise_construct_t);
    let values_1 = (values_1.as_ptr() as *mut std_tuple_int_refref_);
    let values_2 = (values_2.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return {
        let mut __v: std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__  = ZeroInitialization::zero_init();
        std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_3_1(&raw mut __v, LvalueRef::bind(values_0 ), RvalueRef::bind(values_1 ), RvalueRef::bind(values_2 )) ;
        __v
    };
}
pub unsafe fn make_tuple_48(values: *const [libc::c_char; 6]) -> std_tuple_const_char_ptr_ {
    return {
        temporary!(__tmp_3: *const libc::c_char = ZeroInitialization::zero_init());
        {
            let mut __v: std_tuple_const_char_ptr_ = ZeroInitialization::zero_init();
            std_tuple_const_char_ptr_::constructor_2_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_3 = (*values).as_ptr())),
            );
            __v
        }
    };
}
pub unsafe fn forward_as_tuple_49(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = (values.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn forward_as_tuple_50(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<libc::c_char>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut libc::c_char);
    return {
        let mut __v: std_tuple_int_refref__char_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_refref__char_refref_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_apply_51(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a2: std___cpp2rust_indices_0__1__2_,
) -> *mut T {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return ({
        let _args_1: *mut std_allocator_arg_t =
            ((get_38(RvalueRef::bind(t))).as_ptr() as *mut std_allocator_arg_t);
        let _args_2: *const CxxAllocator<i32> =
            ((get_39(RvalueRef::bind(t))).as_ptr() as *const CxxAllocator<i32>);
        let _args_3: *mut i32 = ((get_40(RvalueRef::bind(t))).as_ptr() as *mut i32);
        __invoke_1(
            RvalueRef::bind(f),
            RvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
            RvalueRef::bind(_args_3),
        )
    });
}
pub unsafe fn apply_52(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> *mut T {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return __cpp2rust_apply_51(
        RvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices_0__1__2_>::default(),
    );
}
pub unsafe fn __cpp2rust_make_from_tuple_53(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) -> T {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return {
        let mut __v: T = ZeroInitialization::zero_init();
        T::constructor_1(
            &raw mut __v,
            (*((get_38(RvalueRef::bind(t))).as_ptr() as *mut std_allocator_arg_t)),
            LvalueRef::bind(((get_39(RvalueRef::bind(t))).as_ptr() as *const CxxAllocator<i32>)),
            (*((get_40(RvalueRef::bind(t))).as_ptr() as *mut i32)),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_make_from_tuple_54(
    __return: *mut (i32, T),
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) {
    let t = (t.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    ({
        let _arg0: std_piecewise_construct_t =
            (*((get_41(RvalueRef::bind(t))).as_ptr() as *mut std_piecewise_construct_t));
        let _first: std_tuple_int_refref_ = {
            let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
            std_tuple_int_refref_::constructor_5(
                &raw mut __v,
                RvalueRef::bind(
                    ((get_42(RvalueRef::bind(t))).as_ptr() as *mut std_tuple_int_refref_),
                ),
            );
            __v
        };
        let _second: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ = {
            let mut __v: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ =
                ZeroInitialization::zero_init();
            std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(((get_43 ( RvalueRef ::bind ( t ) , ) ).as_ptr() as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ ) )) ;
            __v
        };
        pair_construct_55(__return, _arg0, _first, _second)
    });
    return;
}
pub unsafe fn __cpp2rust_make_from_tuple_56(
    __return: *mut CxxVector<i32>,
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
    Constructor::construct(
        (__return),
        (
            ((*((get_44(RvalueRef::bind(t))).as_ptr() as *mut i32)) as usize),
            ((get_45(RvalueRef::bind(t))).as_ptr() as *mut i32).bind_lvalue_const(),
        ),
    );
    return;
}
pub unsafe fn make_from_tuple_57(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> T {
    let t = (t.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    return __cpp2rust_make_from_tuple_53(
        RvalueRef::bind(t),
        <std___cpp2rust_indices_0__1__2_>::default(),
    );
}
pub unsafe fn make_from_tuple_58(
    __return: *mut (i32, T),
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) {
    let t = (t.as_ptr() as *mut std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ );
    __cpp2rust_make_from_tuple_54(
        __return,
        RvalueRef::bind(t),
        <std___cpp2rust_indices_0__1__2_>::default(),
    );
    return;
}
pub unsafe fn make_from_tuple_59(
    __return: *mut CxxVector<i32>,
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) {
    let t = (t.as_ptr() as *mut std_tuple_int_refref__int_refref__const_std_allocator_int__ref_);
    __cpp2rust_make_from_tuple_56(
        __return,
        RvalueRef::bind(t),
        <std___cpp2rust_indices_0__1__2_>::default(),
    );
    return;
}
pub unsafe fn __cpp2rust_element_order_60(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    {
        return ({
            let _a: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = a ;
            operator_cmp_61(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_62(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = ((get_37 ( LvalueRef ::bind ( a ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ;
            let _b: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = ((get_37 ( LvalueRef ::bind ( b ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ;
            __cpp2rust_element_order_60(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_63(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_63(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    {
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_64(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    let b = (b.as_ptr() as *const std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    return __cpp2rust_tuple_order_62(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_char_ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_char_ {
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) -> libc::c_char {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        {
            return (0 as libc::c_char);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr2arr ( __return: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 2] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_1 = (args_1.as_ptr() as *mut i32 ); { { std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_12_1(__return, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(allocator ), RvalueRef::bind(args_1 ), args_2 ) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __return: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { { std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_2(__return, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(allocator ), RvalueRef::bind(args )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }pub unsafe fn __cpp2rust_new_node_65 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args_1: LvalueRef<Const<std_piecewise_construct_t >>, args_2: RvalueRef<std_tuple_int_refref_ >, args_3: RvalueRef<std_tuple_int_refref__char_refref_ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args_1 = (args_1.as_ptr() as *const std_piecewise_construct_t);
    let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref_);
    let args_3 = (args_3.as_ptr() as *mut std_tuple_int_refref__char_refref_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p, LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_66 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_2(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_67 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_3(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_68 ( allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)> >>, args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_4(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_69(
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_70(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> std_pmr_polymorphic_allocator_char_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_char_  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_71(
    __return: *mut CxxAllocator<(i32, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_72(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_char_ = a;
            operator_eq_73(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_74(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_75(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return __cpp2rust_same_allocator_72(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_76(
    a: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    let b = (b.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_77(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_char_>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_78(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_79(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_80(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_81(
    allocator: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
    let other = (other.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>);
    {}
}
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
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_83(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_83(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
}
pub unsafe fn operator_cmp_84(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
pub unsafe fn operator_shl_85(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    return LvalueRef::bind({
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const chars),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const chars),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            ));
            &mut (*out)
        })
    });
}
pub static mut npos_86: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_cmp_61(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    return ({
        let _a: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_84(_a, _b)
    });
}
pub unsafe fn operator_shl_87(
    os: LvalueRef<Stream>,
    s: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let s = (s.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    return LvalueRef ::bind ( & mut ( * ((( { let _out: *mut Stream  = os ; operator_shl_85 ( LvalueRef ::bind ( _out ) , std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , ) } ) ).as_ptr() as *mut Stream ) ) ) ;
}
pub type anon_88 = usize;
pub const anon_88___local: anon_88 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: std_pmr_polymorphic_allocator_char_,
}
impl std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write((0 as libc::c_char));
        (&raw mut (*this).allocator_).write((*allocator));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            temporary!(__tmp_5: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_5 = __cpp2rust_copied_70 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        ({
            let _chars: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write((0 as libc::c_char));
        (&raw mut (*this).allocator_).write((*other).allocator_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(allocator )) ;
        ({
            let _chars: *const libc::c_char = chars;
            let _n: usize  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( chars , ) ;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<libc::c_char>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if (((*this).capacity_) > (anon_88___local as usize)) {
            (*this).capacity_
        } else {
            (anon_88___local as usize)
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__grow ( LvalueRef::bind(this ) , _n , )
            });
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( ( * this ) . data_ . offset ( ( ( * this ) . size_ ) as isize ) , chars , n , ) ;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( ( * this ) . data_ . offset ( ( ( * this ) . size_ ) as isize ) , chars , n , ) ;
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef::bind(if (((this).cast_const()) == (other)) {
            ( & mut ( * this ) as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ )
        } else {
            ( ((( { let _chars: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((this) != (other)) {
            if ({
                let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
                let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_takes_memory_75(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut libc::c_char = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this ) , ) ;
                ({
                    let _allocator: *mut std_pmr_polymorphic_allocator_char_ =
                        &mut (*this).allocator_;
                    let _other: *mut std_pmr_polymorphic_allocator_char_ = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_77(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                ({
                    let _chars: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((( { let _n: usize  = ( * this ) . size_ ; std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(( this ) .cast_const() ) , pos , n , ) ;
        if ((n) != (0_usize)) {
            ({
                let _to: *mut libc::c_char = (*this).data_.offset((pos) as isize);
                let _from: *const libc::c_char =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( _to , _from , _n , )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const libc::c_char,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(( this ) .cast_const() ) , pos , n , ) ;
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced : *mut libc::c_char = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced , ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this ) , ) ) .cast_const() , pos , ) ;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        ({
            let _to: *mut libc::c_char = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( _to , _from , _n , )
        });
        ({
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , size , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const libc::c_char)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn get_allocator(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return (*this).allocator_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_6: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_6 = (0 as libc::c_char));
                char_traits_eq_89(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut libc::c_char)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((pos) > ((*this).size_)) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = (0 as libc::c_char);
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            let mut allocated: *mut libc::c_char = allocator_traits_allocate_90(
                LvalueRef::bind(&mut (*this).allocator_),
                (n).wrapping_add(1_usize),
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) <= (n)) {
                    'for_body: {
                        allocator_traits_construct_91(
                            LvalueRef::bind(&mut (*this).allocator_),
                            allocated.offset((i) as isize),
                        );
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            if !((allocated).is_null()) {
                allocator_traits_deallocate_92(
                    LvalueRef::bind(&mut (*this).allocator_),
                    allocated,
                    (n).wrapping_add(1_usize),
                );
            }
        }
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ({
            let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
            let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
            __cpp2rust_same_allocator_72(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        } else {
            ({
                let _chars: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
            });
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ( ( n ) > ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::max_size ( LvalueRef::bind(this ) , ) ) ) { std::process::abort() ;
}
        return if ( ( ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this ) , ) ) ) ) ) && ( ( ( n ) > ( ( anon_88___local as usize ) ) ) ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let mut capacity : usize = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut libc::c_char = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        ({
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( grown , _from , _n , )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
}
impl Destructible
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        ({
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
    }
}
impl CopyAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
                let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_replaces_allocator_79(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut libc::c_char = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut std_pmr_polymorphic_allocator_char_ = &mut (*this).allocator_;
                let _other: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_copy_allocator_80(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_72 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_73 ( LvalueRef::bind(this ) , RvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_93: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource ); std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) } }
impl Downcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ); return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ;
} pub unsafe fn exchange ( this: LvalueRef<Self> , mut value : *mut std_pmr_memory_resource , mut _a1 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ); return ::libcc2rs::atomic_exchange_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) , value ) ;
} }
impl Default for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >::default() , } } } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource ); std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base.__base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    value_: *mut std_pmr_memory_resource,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource>) {
        let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut std_pmr_memory_resource {
        let this =
            (this.as_ptr() as *const std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_);
        return (&mut (*(&raw const (*this).value_).cast_mut())
            as *mut *mut std_pmr_memory_resource);
    }
}
impl Default for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ { unsafe fn upcast(__p: *mut std_atomic_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std_atomic_std_pmr_memory_resource_ptr_  { (derived_ptr!(__p, std_atomic_std_pmr_memory_resource_ptr_, __base) as *mut std_atomic_std_pmr_memory_resource_ptr_ ) } }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ { unsafe fn upcast(__p: *mut std_atomic_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std_atomic_std_pmr_memory_resource_ptr_  { (derived_ptr!(__p, std_atomic_std_pmr_memory_resource_ptr_, __base.__base) as *mut std_atomic_std_pmr_memory_resource_ptr_ ) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_>
    for std_atomic_std_pmr_memory_resource_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_std_pmr_memory_resource_ptr_,
    ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
        (base_ptr!(__p, __base.__base.__base)
            as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_)
    }
}
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_>
    for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
    ) -> *mut std_atomic_std_pmr_memory_resource_ptr_ {
        (derived_ptr!(
            __p,
            std_atomic_std_pmr_memory_resource_ptr_,
            __base.__base.__base
        ) as *mut std_atomic_std_pmr_memory_resource_ptr_)
    }
}
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut std_pmr_memory_resource) {
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
}
impl Default for std_atomic_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_pmr_memory_resource_ptr_ { __base : <std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_pmr_memory_resource {
    pub __vptr: VPtr<std_pmr_memory_resource_VTable>,
}
pub struct std_pmr_memory_resource_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_pmr_memory_resource, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_pmr_memory_resource),
    pub __destroy: unsafe fn(*mut std_pmr_memory_resource),
    pub do_allocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, usize, usize) -> *mut ::libc::c_void,
    pub do_deallocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, *mut ::libc::c_void, usize, usize),
    pub do_is_equal: unsafe fn(
        LvalueRef<Const<std_pmr_memory_resource>>,
        LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool,
}
impl std_pmr_memory_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_memory_resource>(c"NSt3pmr15memory_resourceE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        do_allocate: |__this, __a0, __a1| pure_virtual_call(),
        do_deallocate: |__this, __a0, __a1, __a2| pure_virtual_call(),
        do_is_equal: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_allocate;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_deallocate;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_memory_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_pmr_memory_resource))
            .__vptr
            .get()
            .do_is_equal;
        __f(this, __a0)
    }
}
impl Polymorphic for std_pmr_memory_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr_memory_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_memory_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_memory_resource) {
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_memory_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_memory_resource);
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_pmr_memory_resource>>) {
        let _a0 = (_a0.as_ptr() as *const std_pmr_memory_resource);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        return std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(this),
            bytes,
            alignment,
        );
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(this),
            memory,
            bytes,
            alignment,
        );
    }
    pub unsafe fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_memory_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
}
impl Destructible for std_pmr_memory_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn operator_eq_95(
    a: LvalueRef<Const<std_pmr_memory_resource>>,
    b: LvalueRef<Const<std_pmr_memory_resource>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_memory_resource);
    let b = (b.as_ptr() as *const std_pmr_memory_resource);
    return ((a) == (b))
        || (std_pmr_memory_resource::is_equal(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_pmr___cpp2rust_new_delete_resource {
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_new_delete_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_new_delete_resource>(
            c"NSt3pmr30__cpp2rust_new_delete_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_new_delete_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *const std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr___cpp2rust_new_delete_resource {
    unsafe fn upcast(
        __p: *mut std_pmr___cpp2rust_new_delete_resource,
    ) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr___cpp2rust_new_delete_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr___cpp2rust_new_delete_resource {
        (derived_ptr!(__p, std_pmr___cpp2rust_new_delete_resource, __base)
            as *mut std_pmr___cpp2rust_new_delete_resource)
    }
}
impl Polymorphic for std_pmr___cpp2rust_new_delete_resource {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std_pmr___cpp2rust_new_delete_resource,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr___cpp2rust_new_delete_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        if ((alignment) > (16_u64 as usize)) {
            return c_aligned_malloc((bytes), ((alignment) as usize));
        }
        return c_malloc((bytes));
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        if ((alignment) > (16_u64 as usize)) {
            c_free((memory));
        } else {
            c_free((memory));
        }
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_pmr___cpp2rust_new_delete_resource>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
pub unsafe fn new_delete_resource_96() -> *mut std_pmr_memory_resource {
    libcc2rs::LazyStatic::get(&raw mut resource_97);
    return (*libcc2rs::LazyStatic::get(&raw mut resource_97));
}
pub unsafe fn __cpp2rust_default_resource_98() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_>
{
    &mut **libcc2rs::LazyStatic::get(&raw mut resource_99);
    return LvalueRef::bind(&mut (*&mut **libcc2rs::LazyStatic::get(&raw mut resource_99)));
}
pub unsafe fn get_default_resource_100() -> *mut std_pmr_memory_resource {
    return std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(&raw const ( * ((__cpp2rust_default_resource_98 ( ) ).as_ptr() as *mut std_atomic_std_pmr_memory_resource_ptr_ ) ) . __base . __base ) , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_93)) , ) ;
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_char_ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource) {
        (&raw mut (*this).resource_).write(resource);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64).wrapping_mul((::std::mem::size_of::<libc::c_char>() as u64)) as usize),
            ::std::mem::align_of::<libc::c_char>(),
        ) as *mut libc::c_char);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut libc::c_char,
        mut count: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64).wrapping_mul((::std::mem::size_of::<libc::c_char>() as u64)) as usize),
            ::std::mem::align_of::<libc::c_char>(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        return <std_pmr_polymorphic_allocator_char_>::default();
    }
    pub unsafe fn resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        return (*this).resource_;
    }
    pub unsafe fn construct_14_char(this: LvalueRef<Self>, mut object: *mut libc::c_char) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        {
            let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_char_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( & ( * this ) ) , ) ) ;
            __p
        };
    }
}
impl Default for std_pmr_polymorphic_allocator_char_ {
    fn default() -> Self {
        unsafe {
            std_pmr_polymorphic_allocator_char_ {
                resource_: get_default_resource_100(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource , ) { (&raw mut (*this).resource_).write(resource ); } pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) , ::std::mem::align_of::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() , ) as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , mut count : usize , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) , ::std::mem::align_of::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() , ) ;
} pub unsafe fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return <std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >::default() ;
} pub unsafe fn resource ( this: LvalueRef<Const<Self>> , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return ( * this ) . resource_ ;
} pub unsafe fn construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______int_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut object : *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_1 = (args_1.as_ptr() as *mut i32 ); { let __p: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  = (( object as *mut ::libc::c_void ) ).cast(); std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr2arr ( __p , LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
__p } ;
} pub unsafe fn construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , args: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { let __p: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  = (( object as *mut ::libc::c_void ) ).cast(); std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __p , LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( args ) , ) ;
__p } ;
} pub unsafe fn destroy_15_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn default() -> Self { unsafe { std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { resource_ : get_default_resource_100 ( ) , } } } }
pub unsafe fn operator_eq_73(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    return ({
        let _a: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind(&raw const (*a))));
        let _b: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind(&raw const (*b))));
        operator_eq_95(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
static mut resource_97: libcc2rs::LazyStatic<*mut std_pmr_memory_resource> =
    libcc2rs::LazyStatic::new(|| unsafe {
        (base_ptr!(
            {
                let __p: *mut std_pmr___cpp2rust_new_delete_resource = Box::leak(Box::new(
                    <std_pmr___cpp2rust_new_delete_resource>::zero_init(),
                ));
                std_pmr___cpp2rust_new_delete_resource::constructor_1(__p);
                __p
            },
            __base
        ) as *mut std_pmr_memory_resource)
    });
static mut resource_99: libcc2rs::LazyStatic<Box<std_atomic_std_pmr_memory_resource_ptr_>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: Box<std_atomic_std_pmr_memory_resource_ptr_> =
                Box::new(ZeroInitialization::zero_init());
            std_atomic_std_pmr_memory_resource_ptr_::constructor_2(
                &raw mut *__v,
                new_delete_resource_96(),
            );
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn key ( value: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> LvalueRef<Const<i32 >> { let value = (value.as_ptr() as *const (i32, Vec<libc::c_char>) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __allocator_ : *mut CxxAllocator<(i32, Vec<libc::c_char>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ( * this ) . __node_ ; __cpp2rust_delete_69 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_1(this: *mut Self, args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) { let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t ); let args_1 = (args_1.as_ptr() as *mut std_tuple_int_refref_ ); let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__char_refref_ ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); pair_construct_101 ( &raw mut (*this).value , ( * args_0 ) , { let mut __v: std_tuple_int_refref_  = ZeroInitialization::zero_init(); std_tuple_int_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_1 )) ;
__v } , { let mut __v: std_tuple_int_refref__char_refref_  = ZeroInitialization::zero_init(); std_tuple_int_refref__char_refref_::constructor_5(&raw mut __v, RvalueRef::bind(args_2 )) ;
__v } , ) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) { let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, Vec<libc::c_char>) >, ) { let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<i32 >, ) { let key = (key.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
(&raw mut (*&raw mut (*this).value).1).write(vec![0] ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
pub unsafe fn __cpp2rust_tree_next_102(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_103(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_104(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_105(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_104(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_106(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_104(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_107(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_105(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_106(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_106(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_105(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, Vec<libc::c_char>) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, Vec<libc::c_char>) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value as *mut (i32, Vec<libc::c_char>) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_102 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_102 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *mut (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<(i32, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (i32, Vec<libc::c_char>) ; type Pointer = *const (i32, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(i32, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_108(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_71 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); __cpp2rust_delete_69 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); if ( { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = & position ; temporary!(__tmp_7 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_108 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_103 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_107 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_9, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_9 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t ); let args_1 = (args_1.as_ptr() as *mut std_tuple_int_refref_ ); let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__char_refref_ ); ( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this ) , __return , _node , ) } ) ;
return ;
;
} unsafe fn __new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *const std_piecewise_construct_t ); let args_1 = (args_1.as_ptr() as *mut std_tuple_int_refref_ ); let args_2 = (args_2.as_ptr() as *mut std_tuple_int_refref__char_refref_ ); return __cpp2rust_new_node_65 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_66 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let args = (args.as_ptr() as *const (i32, Vec<libc::c_char>) ); return __cpp2rust_new_node_67 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let args = (args.as_ptr() as *mut (i32, Vec<libc::c_char>) ); return __cpp2rust_new_node_68 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_81 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_76 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_78 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char___value_compare {
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_> for std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn upcast(__p: *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ) } }
impl Downcast<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ) -> *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (derived_ptr!(__p, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base) as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_10, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_10 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ( { temporary!(__tmp_11 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_11 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
pub unsafe fn uses_allocator_construction_args_109(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args_ = (args_.as_ptr() as *mut i32);
    {
        {
            return {
                let mut __v: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_  = ZeroInitialization::zero_init();
                std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) ), LvalueRef::bind(a_ ), RvalueRef::bind(args_ )) ;
                __v
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn uses_allocator_construction_args_110(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> std_tuple_int_refref_ {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args_ = (args_.as_ptr() as *mut i32);
    {
        const _: () = assert!(true, "is_constructible_v<_Tp, _Args...>");;
        return {
            let mut __v: std_tuple_int_refref_ = ZeroInitialization::zero_init();
            std_tuple_int_refref_::constructor_3_1(&raw mut __v, RvalueRef::bind(args_));
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn uses_allocator_construction_args_111(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) -> std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args__1 = (args__1.as_ptr() as *mut i32);
    let args__2 = (args__2.as_ptr() as *mut i32);
    {
        {
            const _: () = assert!(true, "is_constructible_v<_Tp, _Args..., const _Alloc&>");;
            return {
                let mut __v: std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ =
                    ZeroInitialization::zero_init();
                std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::constructor_3_1(
                    &raw mut __v,
                    RvalueRef::bind(args__1),
                    RvalueRef::bind(args__2),
                    LvalueRef::bind(a_),
                );
                __v
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn uses_allocator_construction_args_112 ( a_: LvalueRef<Const<CxxAllocator<i32> >>, u_: RvalueRef<i32 >, v_: RvalueRef<i32 >, ) -> std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__{
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let u_ = (u_.as_ptr() as *mut i32);
    let v_ = (v_.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_12: std_tuple_int_refref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_12 =
                    uses_allocator_construction_args_110(LvalueRef::bind(a_), RvalueRef::bind(u_),)
            );
            temporary!(
                __tmp_13 =
                    uses_allocator_construction_args_109(LvalueRef::bind(a_), RvalueRef::bind(v_),)
            );
            make_tuple_47(
                LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0))),
                RvalueRef::bind(&mut __tmp_12),
                RvalueRef::bind(&mut __tmp_13),
            )
        })
    };
}
pub unsafe fn make_obj_using_allocator_113(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> T {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args_ = (args_.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_14: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_14 = uses_allocator_construction_args_109(
                    LvalueRef::bind(a_),
                    RvalueRef::bind(args_),
                )
            );
            make_from_tuple_57(RvalueRef::bind(&mut __tmp_14))
        })
    };
}
pub unsafe fn make_obj_using_allocator_114(
    __return: *mut (i32, T),
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args__1 = (args__1.as_ptr() as *mut i32);
    let args__2 = (args__2.as_ptr() as *mut i32);
    {
        temporary!(__tmp_15: std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_15 = ({
                    let _u_: *mut i32 = args__1;
                    let _v_: *mut i32 = args__2;
                    uses_allocator_construction_args_112(
                        LvalueRef::bind(a_),
                        RvalueRef::bind(_u_),
                        RvalueRef::bind(_v_),
                    )
                })
            );
            make_from_tuple_58(__return, RvalueRef::bind(&mut __tmp_15))
        })
    };
    return;
}
pub unsafe fn make_obj_using_allocator_115(
    __return: *mut CxxVector<i32>,
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args__1 = (args__1.as_ptr() as *mut i32);
    let args__2 = (args__2.as_ptr() as *mut i32);
    {
        temporary!(__tmp_16: std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_16 = ({
                    let _args__1: *mut i32 = args__1;
                    let _args__2: *mut i32 = args__2;
                    uses_allocator_construction_args_111(
                        LvalueRef::bind(a_),
                        RvalueRef::bind(_args__1),
                        RvalueRef::bind(_args__2),
                    )
                })
            );
            make_from_tuple_59(__return, RvalueRef::bind(&mut __tmp_16))
        })
    };
    return;
}
pub unsafe fn uninitialized_construct_using_allocator_116(
    mut p_: *mut T,
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> *mut T {
    let a_ = (a_.as_ptr() as *const CxxAllocator<i32>);
    let args_ = (args_.as_ptr() as *mut i32);
    return {
        temporary!(__tmp_17: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_17 = lambda!(
                    Generic,
                    {
                        let p_: *mut *mut T = &mut p_;
                    },
                    |xs__0: RvalueRef<std_allocator_arg_t>,
                     xs__1: LvalueRef<Const<CxxAllocator<i32>>>,
                     xs__2: RvalueRef<i32>|
                     -> *mut T {
                        let xs__0 = (xs__0.as_ptr() as *mut std_allocator_arg_t);
                        let xs__1 = (xs__1.as_ptr() as *const CxxAllocator<i32>);
                        let xs__2 = (xs__2.as_ptr() as *mut i32);
                        return construct_at_117(
                            (*p_),
                            RvalueRef::bind(xs__0),
                            LvalueRef::bind(xs__1),
                            RvalueRef::bind(xs__2),
                        );
                    }
                )
            );
            temporary!(
                __tmp_18 = uses_allocator_construction_args_109(
                    LvalueRef::bind(a_),
                    RvalueRef::bind(args_),
                )
            );
            apply_52(
                RvalueRef::bind(&mut __tmp_17),
                RvalueRef::bind(&mut __tmp_18),
            )
        })
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct T {
    pub k: i32,
}
impl T {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        _a1: LvalueRef<Const<CxxAllocator<i32>>>,
        mut x: i32,
    ) {
        let _a1 = (_a1.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).k).write(x);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    more_118();
    let mut a: CxxAllocator<i32> = CxxAllocator::zero_init();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    object!(
        t,
        T::constructor_1(
            (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)),
            LvalueRef::bind(&a),
            3
        )
    );
    {
        {
            (*libcc2rs::cout_unsafe()).put((t.k));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        q,
        (std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |q| {
            temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(q, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(& a ), RvalueRef::bind(temporary!(__tmp_19 = 1 ) ), & std::mem::transmute(*b"x\0") )
        }
    );
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*((get_25(LvalueRef::bind(&mut q))).as_ptr() as *mut Vec<libc::c_char>))),
            ));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(m, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1());
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_tuple_int_refref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_tuple_int_refref__char_refref_ = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_20 = ({
                        temporary!(__tmp_21 = 1);
                        forward_as_tuple_49(RvalueRef::bind(&mut __tmp_21))
                    })
                );
                temporary!(
                    __tmp_22 = ({
                        temporary!(__tmp_23 = 3);
                        temporary!(__tmp_24 = ('z' as libc::c_char));
                        forward_as_tuple_50(
                            RvalueRef::bind(&mut __tmp_23),
                            RvalueRef::bind(&mut __tmp_24),
                        )
                    })
                );
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0)) ) , RvalueRef ::bind ( & mut __tmp_20 ) , RvalueRef ::bind ( & mut __tmp_22 ) , )
            });
        }
    };
    {
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        {
            {
                ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * ((( { temporary!(__tmp_25 = 1 ); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_25 ) , ) } ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut p: *mut i32 = (Box::leak(Box::new(4)) as *mut i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*p));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut v: *mut ::libc::c_void = c_malloc((16_usize));
    {
        {
            (*libcc2rs::cout_unsafe()).put((!((v).is_null())));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    c_free((v));
    let mut u: T = {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_26 = 9);
            make_obj_using_allocator_113(LvalueRef::bind(&a), RvalueRef::bind(&mut __tmp_26))
        })
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((u.k));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(w, ((i32, T)), |w| {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_27 = 5);
            temporary!(__tmp_28 = 6);
            make_obj_using_allocator_114(
                w,
                LvalueRef::bind(&a),
                RvalueRef::bind(&mut __tmp_27),
                RvalueRef::bind(&mut __tmp_28),
            )
        })
    });
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(((w).0));
            };
            {
                (*libcc2rs::cout_unsafe()).put(((w).1.k));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(z, (CxxVector<i32>), |z| {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_29 = 3);
            temporary!(__tmp_30 = 4);
            make_obj_using_allocator_115(
                z,
                LvalueRef::bind(&a),
                RvalueRef::bind(&mut __tmp_29),
                RvalueRef::bind(&mut __tmp_30),
            )
        })
    });
    {
        match (({
            (*libcc2rs::cout_unsafe()).put((((z).size()) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_31,) => {
                (*__tmp_31).put((*(z).element((2_usize))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(s, S_119::constructor_1());
    let mut r: *mut T = {
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_32 = 8);
            uninitialized_construct_using_allocator_116(
                (s.b.as_mut_ptr() as *mut T),
                LvalueRef::bind(&a),
                RvalueRef::bind(&mut __tmp_32),
            )
        })
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(((*r).k));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union S_119 {
    pub b: [libc::c_char; 4],
}
impl S_119 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(unsafe { std::mem::zeroed() });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_pmr_monotonic_buffer_resource_Block {
    pub next: *mut std_pmr_monotonic_buffer_resource_Block,
    pub memory: *mut ::libc::c_void,
    pub size: usize,
    pub alignment: usize,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_pmr_monotonic_buffer_resource {
    pub __base: std_pmr_memory_resource,
    buffer_: *mut ::libc::c_void,
    buffer_size_: usize,
    position_: *mut ::libc::c_void,
    available_: usize,
    next_size_: usize,
    initial_size_: usize,
    blocks_: *mut std_pmr_monotonic_buffer_resource_Block,
    upstream_: *mut std_pmr_memory_resource,
}
impl std_pmr_monotonic_buffer_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_monotonic_buffer_resource>(
            c"NSt3pmr25monotonic_buffer_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_monotonic_buffer_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr_monotonic_buffer_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *mut std_pmr_monotonic_buffer_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr_monotonic_buffer_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *mut std_pmr_monotonic_buffer_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr_monotonic_buffer_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *const std_pmr_monotonic_buffer_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_monotonic_buffer_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr_monotonic_buffer_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_monotonic_buffer_resource {
    unsafe fn upcast(__p: *mut std_pmr_monotonic_buffer_resource) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr_monotonic_buffer_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr_monotonic_buffer_resource {
        (derived_ptr!(__p, std_pmr_monotonic_buffer_resource, __base)
            as *mut std_pmr_monotonic_buffer_resource)
    }
}
impl Polymorphic for std_pmr_monotonic_buffer_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr_monotonic_buffer_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_monotonic_buffer_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_monotonic_buffer_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_monotonic_buffer_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    pub unsafe fn constructor_1(this: *mut Self, mut upstream: *mut std_pmr_memory_resource) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this,
            std::ptr::null_mut(),
            0_usize,
            upstream,
        );
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut initial_size: usize,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).buffer_size_).write(0_usize);
        (&raw mut (*this).position_).write(std::ptr::null_mut());
        (&raw mut (*this).available_).write(0_usize);
        (&raw mut (*this).next_size_).write(if ((initial_size) == (0_usize)) {
            1_usize
        } else {
            initial_size
        });
        (&raw mut (*this).initial_size_).write((*this).next_size_);
        (&raw mut (*this).blocks_).write(std::ptr::null_mut());
        (&raw mut (*this).upstream_).write(upstream);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut size: usize,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        (&raw mut (*this).buffer_).write(buffer);
        (&raw mut (*this).buffer_size_).write(size);
        (&raw mut (*this).position_).write(buffer);
        (&raw mut (*this).available_).write(size);
        (&raw mut (*this).next_size_).write(if ((size) == (0_usize)) {
            128_usize
        } else {
            (size).wrapping_add((size).wrapping_div(2_usize))
        });
        (&raw mut (*this).initial_size_).write((*this).next_size_);
        (&raw mut (*this).blocks_).write(std::ptr::null_mut());
        (&raw mut (*this).upstream_).write(upstream);
    }
    pub unsafe fn constructor_4(this: *mut Self) {
        std_pmr_monotonic_buffer_resource::constructor_1(this, get_default_resource_100());
    }
    pub unsafe fn constructor_5(this: *mut Self, mut initial_size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_2(
            this,
            initial_size,
            get_default_resource_100(),
        );
    }
    pub unsafe fn constructor_6(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this,
            buffer,
            size,
            get_default_resource_100(),
        );
    }
    pub unsafe fn release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        'loop_: while !(((*this).blocks_).is_null()) {
            let mut next: *mut std_pmr_monotonic_buffer_resource_Block = (*(*this).blocks_).next;
            ({
                let _memory: *mut ::libc::c_void = (*(*this).blocks_).memory;
                let _bytes: usize = (*(*this).blocks_).size;
                let _alignment: usize = (*(*this).blocks_).alignment;
                std_pmr_memory_resource::deallocate(
                    LvalueRef::bind(&raw mut (*(*this).upstream_)),
                    _memory,
                    _bytes,
                    _alignment,
                )
            });
            {
                let __p = (*this).blocks_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).blocks_ = next;
        }
        (*this).position_ = (*this).buffer_;
        (*this).available_ = (*this).buffer_size_;
        (*this).next_size_ = (*this).initial_size_;
    }
    pub unsafe fn upstream_resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        return (*this).upstream_;
    }
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        if ((bytes) == (0_usize)) {
            bytes = 1_usize;
        }
        let mut padding: usize = std_pmr_monotonic_buffer_resource::__padding(
            LvalueRef::bind((this).cast_const()),
            alignment,
        );
        if (((*this).position_).is_null())
            || (((padding).wrapping_add(bytes)) > ((*this).available_))
        {
            let mut size: usize = if ((bytes) > ((*this).next_size_)) {
                bytes
            } else {
                (*this).next_size_
            };
            let mut block_alignment: usize =
                (if ((alignment) > (::std::mem::align_of::<[u128; 2]>())) {
                    (alignment as u64)
                } else {
                    (::std::mem::align_of::<[u128; 2]>() as u64)
                } as usize);
            size = ((((size).wrapping_add(block_alignment)).wrapping_sub(1_usize))
                .wrapping_div(block_alignment))
            .wrapping_mul(block_alignment);
            let mut memory: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
                LvalueRef::bind(&raw mut (*(*this).upstream_)),
                size,
                block_alignment,
            );
            (*this).blocks_ = (Box::leak(Box::new(std_pmr_monotonic_buffer_resource_Block {
                next: (*this).blocks_,
                memory: memory,
                size: size,
                alignment: block_alignment,
            })) as *mut std_pmr_monotonic_buffer_resource_Block);
            (*this).position_ = memory;
            (*this).available_ = size;
            (*this).next_size_ = (size).wrapping_add((size).wrapping_div(2_usize));
            padding = 0_usize;
        }
        let mut allocated: *mut ::libc::c_void =
            (((*this).position_ as *mut u8).offset((padding) as isize) as *mut ::libc::c_void);
        (*this).position_ =
            ((allocated as *mut u8).offset((bytes) as isize) as *mut ::libc::c_void);
        (*this).available_ = ((*this).available_).wrapping_sub((padding).wrapping_add(bytes));
        return allocated;
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
        mut _a1: usize,
        mut _a2: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    unsafe fn __padding(this: LvalueRef<Const<Self>>, mut alignment: usize) -> usize {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        let mut over: usize =
            ((((*this).position_ as usize) as u64).wrapping_rem((alignment as u64)) as usize);
        return if ((over) == (0_usize)) {
            0_usize
        } else {
            (alignment).wrapping_sub(over)
        };
    }
}
impl Destructible for std_pmr_monotonic_buffer_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        std_pmr_monotonic_buffer_resource::release(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn more_118() {
    object!(r, std_pmr_monotonic_buffer_resource::constructor_4());
    object!(
        a,
        std_pmr_polymorphic_allocator_char_::constructor_2(
            (&mut r.__base as *mut std_pmr_memory_resource)
        )
    );
    object!(t, (std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ), |t| { temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());temporary!(__tmp_34: std_tuple_const_char_ptr_ = ZeroInitialization::zero_init());std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_12_2(t, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(& a ), RvalueRef::bind(temporary!(__tmp_33 = 1 ) ), & std::mem::transmute(*b"two\0") , RvalueRef::bind(temporary!(__tmp_34 = make_tuple_48 ( & std::mem::transmute(*b"three\0") , ) ) ))  });
    {
        temporary!(__tmp_38: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
        match ((match ((match ((((( { let _os: *mut Stream  = & mut (*libcc2rs::cout_unsafe()) ; operator_shl_87 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( ((get_30 ( LvalueRef ::bind ( & mut t ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) , ) } ) ).as_ptr() as *mut Stream )  as *mut Stream ),) { (__tmp_37,) => { {(( * __tmp_37 ) ).put((( ( { temporary!(__tmp_38 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * ((get_30 ( LvalueRef ::bind ( & mut t ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) ); operator_eq_73 ( LvalueRef ::bind ( & mut __tmp_38 ) , LvalueRef ::bind ( & a ) , ) } ) ) ));&raw mut (( * __tmp_37 ) )} } }  as *mut Stream ),) { (__tmp_36,) => { {(( * __tmp_36 ) ).put((( ( { temporary!(__tmp_39 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * ((get_32 ( LvalueRef ::bind ( ((get_31 ( LvalueRef ::bind ( & mut t ) , ) ).as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) ); operator_eq_73 ( LvalueRef ::bind ( & mut __tmp_39 ) , LvalueRef ::bind ( & a ) , ) } ) ) ));&raw mut (( * __tmp_36 ) )} } }  as *mut Stream ),) { (__tmp_35,) => { {(( * __tmp_35 ) ).put((( '\n' as libc::c_char ) ));} } }
    };
    object!(u, std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_14_3((*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(& a ), RvalueRef::bind(& mut t )));
    object!(v, std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_10_1((*libcc2rs::LazyStatic::get(&raw mut allocator_arg_2)) , LvalueRef::bind(& a )));
    match ((match ((match ((((( { let _os: *mut Stream  = & mut (*libcc2rs::cout_unsafe()) ; operator_shl_87 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( ((get_30 ( LvalueRef ::bind ( & mut u ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) , ) } ) ).as_ptr() as *mut Stream )  as *mut Stream ),) { (__tmp_42,) => { {(( * __tmp_42 ) ).put((( * ((get_33 ( LvalueRef ::bind ( & mut v ) , ) ).as_ptr() as *mut i32 ) ) ));&raw mut (( * __tmp_42 ) )} } }  as *mut Stream ),) { (__tmp_41,) => { {(( * __tmp_41 ) ).put((( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind(&raw const ( * ((get_30 ( LvalueRef ::bind ( & mut v ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) as u64 ) ));&raw mut (( * __tmp_41 ) )} } }  as *mut Stream ),) { (__tmp_40,) => { {(( * __tmp_40 ) ).put((( '\n' as libc::c_char ) ));} } } ;
    object!(w, (CxxVector<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> ), |w| { temporary!(__tmp_43: std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ = ZeroInitialization::zero_init());Constructor::construct((w), ((temporary!(__tmp_43, std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(&raw mut __tmp_43, ( & mut r . __base as *mut std_pmr_memory_resource ) ) )).bind_lvalue_const(),))  });
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (1)),
            (c"x".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2]),
        ),
    );
    {
        temporary!(__tmp_45: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_44 = {
                    ({
                        temporary!(__tmp_45 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * ((get_34 ( LvalueRef ::bind ( & mut (*(w ).element((0_usize ))) ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) );
                        operator_eq_73(LvalueRef::bind(&mut __tmp_45), LvalueRef::bind(&a))
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_44));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
}
pub unsafe fn raw_address_120(object: LvalueRef<T>) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut T);
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_117(
    mut location: *mut T,
    args_1: RvalueRef<std_allocator_arg_t>,
    args_2: LvalueRef<Const<CxxAllocator<i32>>>,
    args_3: RvalueRef<i32>,
) -> *mut T {
    let args_1 = (args_1.as_ptr() as *mut std_allocator_arg_t);
    let args_2 = (args_2.as_ptr() as *const CxxAllocator<i32>);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut T = (raw_address_120(LvalueRef::bind(&mut (*location)))).cast();
            T::constructor_1(__p, (*args_1), LvalueRef::bind(args_2), (*args_3));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_traits_allocate_90(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut size: usize,
) -> *mut libc::c_char {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    return std_pmr_polymorphic_allocator_char_::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_92(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut pointer: *mut libc::c_char,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    std_pmr_polymorphic_allocator_char_::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn __allocator_construct_121(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    std_pmr_polymorphic_allocator_char_::construct_14_char(
        LvalueRef::bind(&raw mut (*allocator)),
        object,
    );
}
pub unsafe fn allocator_traits_construct_91(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    __allocator_construct_121(0, LvalueRef::bind(allocator), object);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0__1__2_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_pair_indexes_0__1_ {
    __empty: u8,
}
pub unsafe fn pair_piecewise_122(
    __return: *mut (i32, T),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1__2_,
) {
    let first = (first.as_ptr() as *mut std_tuple_int_refref_);
    let second = (second.as_ptr()
        as *mut std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_);
    {
        (&raw mut (*__return).0).write((*((get_29(LvalueRef::bind(first))).as_ptr() as *mut i32)));
        T::constructor_1(
            &raw mut (*__return).1,
            (*((get_26(LvalueRef::bind(second))).as_ptr() as *mut std_allocator_arg_t)),
            LvalueRef::bind(
                ((get_27(LvalueRef::bind(second))).as_ptr() as *const CxxAllocator<i32>),
            ),
            (*((get_28(LvalueRef::bind(second))).as_ptr() as *mut i32)),
        );
    };
    return;
}
pub unsafe fn pair_piecewise_123(
    __return: *mut (i32, Vec<libc::c_char>),
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__char_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = (first.as_ptr() as *mut std_tuple_int_refref_);
    let second = (second.as_ptr() as *mut std_tuple_int_refref__char_refref_);
    {
        (&raw mut (*__return).0).write((*((get_29(LvalueRef::bind(first))).as_ptr() as *mut i32)));
        (&raw mut (*__return).1).write({
            let mut __tmp_46 =
                { ((*((get_35(LvalueRef::bind(second))).as_ptr() as *mut i32)) as usize) };
            vec![
                (*((get_36(LvalueRef::bind(second),)).as_ptr() as *mut libc::c_char));
                (__tmp_46) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
    };
    return;
}
pub unsafe fn pair_construct_55(
    __return: *mut (i32, T),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
) {
    pair_piecewise_122(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0__1__2_>::default(),
    );
    return;
}
pub unsafe fn pair_construct_101(
    __return: *mut (i32, Vec<libc::c_char>),
    mut _a0: std_piecewise_construct_t,
    mut first: std_tuple_int_refref_,
    mut second: std_tuple_int_refref__char_refref_,
) {
    pair_piecewise_123(
        __return,
        LvalueRef::bind(&mut first),
        LvalueRef::bind(&mut second),
        <cpp2rust_library_pair_indexes_0_>::default(),
        <cpp2rust_library_pair_indexes_0__1_>::default(),
    );
    return;
}
pub unsafe fn char_traits_eq_89(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_83(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , (RvalueRef<i32 >,*const [ libc::c_char ; 2] ,), OrphanRuleMarker> for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn emplace_construct ( a: LvalueRef<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, p: *mut Self , __args: (RvalueRef<i32 >,*const [ libc::c_char ; 2] ,) ) { let (args_2,args_3,) = __args; let a = (a.as_ptr() as *mut std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_2 = (args_2.as_ptr() as *mut i32 ); & ( std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______int_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut ( * a ) ) , p , RvalueRef ::bind ( args_2 ) , args_3 , ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_char_ {
    type ValueType = libc::c_char;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut libc::c_char {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut libc::c_char, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(i32, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, Vec<libc::c_char>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Cpp17AllocatorDestroy<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn destroy ( a: LvalueRef<Self >, p: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::destroy_15_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(&raw mut ( * a ) ) , p , ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { type ValueType = std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; unsafe fn allocate ( a: LvalueRef<Self >, n: usize , ) -> *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let a = (a.as_ptr() as *mut Self ); Self::allocate ( LvalueRef::bind(&raw mut ( * a ) ) , n , ) } unsafe fn deallocate ( a: LvalueRef<Self >, p: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , n: usize , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::deallocate ( LvalueRef::bind(&raw mut ( * a ) ) , p , n , ) ) ;
} unsafe fn select_on_container_copy_construction ( __return: *mut Self , a: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); __return .write ( Self::select_on_container_copy_construction ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Cpp17AllocatorConstruct<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn construct ( a: LvalueRef<Self >, p: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , __args: (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); & ( Self::construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(&raw mut ( * a ) ) , p , RvalueRef ::bind ( args ) , ) ) ;
} unsafe fn construct_at ( __return: *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , a: LvalueRef<Self >, __args: (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl CopyAssignable for std_tuple_const_char_ptr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_char_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut piecewise_construct_0);
    libcc2rs::LazyStatic::get(&raw mut allocator_arg_2);
    libcc2rs::LazyStatic::get(&raw mut value_3);
    libcc2rs::LazyStatic::get(&raw mut npos_86);
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_93);
}
