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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____
{
    base_: RandomAccessIterator<std_stacktrace_entry>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { type DifferenceType = isize ; type ValueType = std_stacktrace_entry ; type Pointer = *const std_stacktrace_entry ; type Reference = LvalueRef<Const<std_stacktrace_entry >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {
    __empty: u8,
}
impl std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___);
        let trace =
            (trace.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        let mut value: usize = std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
            LvalueRef::bind(&raw const (*trace)),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                    LvalueRef::bind(&raw const (*trace)),
                )))
            {
                'for_body: {
                    value = ( ( ( ( value ) . wrapping_mul ( 31_usize ) as u64 ) ) . wrapping_add ( ( std_stacktrace_entry::native_handle ( LvalueRef::bind(&raw const ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * trace ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ) , ) as u64 ) ) as usize ) ;
                }
                i.prefix_inc();
            }
        }
        return value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = (this.as_ptr() as *mut std_logic_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
                (what),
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = (this.as_ptr() as *mut std_out_of_range);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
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
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> bool {
    let a = (a.as_ptr() as *const std_stacktrace_entry);
    let b = (b.as_ptr() as *const std_stacktrace_entry);
    return (((*a).handle_) == ((*b).handle_));
}
pub unsafe fn operator_cmp_1(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_stacktrace_entry);
    let b = (b.as_ptr() as *const std_stacktrace_entry);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*a).handle_), &((*b).handle_)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_stacktrace_entry {
    handle_: usize,
}
impl std_stacktrace_entry {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn native_handle(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_stacktrace_entry);
        return (*this).handle_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_stacktrace_entry);
        return (((*this).handle_) != (0_usize));
    }
    pub unsafe fn description(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_stacktrace_entry);
        __return.write(vec![0]);
        return;
    }
    pub unsafe fn source_file(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_stacktrace_entry);
        __return.write(vec![0]);
        return;
    }
    pub unsafe fn source_line(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const std_stacktrace_entry);
        return 0_u32;
    }
}
impl Default for std_stacktrace_entry {
    fn default() -> Self {
        unsafe { std_stacktrace_entry { handle_: 0_usize } }
    }
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    b: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
    let b = (b.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
    if ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
        &raw const (*a),
    ))) != (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
        &raw const (*b),
    )))) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                &raw const (*a),
            ))))
        {
            'for_body: {
                if !({
                    let _a: *const std_stacktrace_entry  = & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ;
                    let _b: *const std_stacktrace_entry  = & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * b ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ;
                    operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(_b))
                }) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    entries_: CxxVector<std_stacktrace_entry>,
}
impl std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    pub unsafe fn current_1(
        __return: *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>);
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return,
            LvalueRef::bind(allocator),
        );
        return;
    }
    pub unsafe fn current_3(
        __return: *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        mut _a0: usize,
        mut _a1: usize,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>);
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return,
            LvalueRef::bind(allocator),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).entries_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<std_stacktrace_entry>);
        Constructor::construct(
            (&raw mut (*this).entries_),
            ((allocator).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_stacktrace_entry>,
    ) {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        __return.write(((*this).entries_).begin());
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_stacktrace_entry>,
    ) {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        __return.write(((*this).entries_).end());
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        return ((*this).entries_).empty();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        return ((*this).entries_).size();
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        return LvalueRef::bind(&(*((*this).entries_).element((i))));
    }
    pub unsafe fn at(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this =
            (this.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        if ((i)
            >= (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                this,
            ))))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    std_out_of_range::constructor_2(__p, c"basic_stacktrace::at".as_ptr());
                    __p
                },
                "out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return LvalueRef::bind(&(*((*this).entries_).element((i))));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
        Constructor::construct(
            (&raw mut (*this).entries_),
            ((&mut (*_a0).entries_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entries_));
            }
        });
    }
}
pub unsafe fn to_string_3(
    __return: *mut Vec<libc::c_char>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) {
    let entry = (entry.as_ptr() as *const std_stacktrace_entry);
    std_stacktrace_entry::description(LvalueRef::bind(&raw const (*entry)), __return);
    return;
}
pub unsafe fn to_string_4(
    __return: *mut Vec<libc::c_char>,
    trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) {
    let trace =
        (trace.as_ptr() as *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__);
    let mut text: Vec<libc::c_char> = vec![0];
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < (std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                &raw const (*trace),
            ))))
        {
            'for_body: {
                {
                    temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (text ).append_chars(((*temporary!(__tmp_0 = {let mut __s = ({ let mut __v: Vec<libc::c_char>  = ZeroInitialization::zero_init(); to_string_3 ( &raw mut __v , LvalueRef ::bind ( & ( * ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind(&raw const ( * trace ) ) , i , ) ).as_ptr() as *const std_stacktrace_entry ) ) ) , ) ;
__v } ); __s.append_chars(&[(( '\n' as libc::c_char ) )]); __s} ) ) ).chars());
                    }
                };
            }
            i.prefix_inc();
        }
    }
    __return.write(std::mem::replace((&mut text), vec![0]));
    return;
}
pub unsafe fn operator_shl_5(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let entry = (entry.as_ptr() as *const std_stacktrace_entry);
    return LvalueRef::bind({
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_1,
                    to_string_3(&raw mut __tmp_1, LvalueRef::bind(entry),)
                ))),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn where_6(__return: *mut Vec<libc::c_char>) {
    object!(text, (Vec<libc::c_char>), |text| {
        temporary!(__tmp_3: CxxAllocator<std_stacktrace_entry> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2,
                ({
                    temporary!(__tmp_3 = CxxAllocator::zero_init());
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_1(
                        &raw mut __tmp_2,
                        LvalueRef::bind(&mut __tmp_3),
                    )
                })
            );
            to_string_4(text, LvalueRef::bind(&mut __tmp_2))
        })
    });
    __return.write({
        let mut __tmp_4 = {
            if ((text).len() <= 1) || (((text).len() - 1) > (1_usize)) {
                c"ok".as_ptr()
            } else {
                c"?".as_ptr()
            }
        };
        std::slice::from_raw_parts(
            (__tmp_4),
            (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
        )
        .to_vec()
    });
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        trace,
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1()
    );
    object!(
        now,
        (std_basic_stacktrace_std_allocator_std_stacktrace_entry__),
        |now| {
            temporary!(__tmp_5: CxxAllocator<std_stacktrace_entry> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_5 = CxxAllocator::zero_init());
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_3(
                    now,
                    0_usize,
                    5_usize,
                    LvalueRef::bind(&mut __tmp_5),
                )
            })
        }
    );
    {
        temporary!(__tmp_10: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_9 = {
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::empty(
                        LvalueRef::bind(&raw const trace),
                    )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_9));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(
                        ((std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                            LvalueRef::bind(&raw const now),
                        )) <= (5_usize)),
                    );
                    &raw mut (*__tmp_8)
                }
            } as *mut Stream),)
            {
                (__tmp_7,) => {
                    (( * __tmp_7 ) ).put((( ( { let _a: *const std_basic_stacktrace_std_allocator_std_stacktrace_entry__  = & trace ; temporary!(__tmp_10, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(&raw mut __tmp_10) ); operator_eq_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) } ) ) ));
                    &raw mut (*__tmp_7)
                }
            } as *mut Stream),)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put_str(&string_bytes(
                        (&(*temporary!(__tmp_11, where_6(&raw mut __tmp_11,)))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        object!(
            __begin1,
            (RandomAccessIterator<std_stacktrace_entry>),
            |__begin1| std_basic_stacktrace_std_allocator_std_stacktrace_entry__::begin(
                LvalueRef::bind(&raw const trace),
                __begin1,
            )
        );
        object!(
            __end1,
            (RandomAccessIterator<std_stacktrace_entry>),
            |__end1| std_basic_stacktrace_std_allocator_std_stacktrace_entry__::end(
                LvalueRef::bind(&raw const trace),
                __end1,
            )
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const std_stacktrace_entry =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const std_stacktrace_entry));
            match (((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_5(LvalueRef::bind(_os), LvalueRef::bind(entry))
            })
            .as_ptr() as *mut Stream) as *mut Stream),)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put(('\n' as libc::c_char));
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::at(
            LvalueRef::bind(&raw const trace),
            3_usize,
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"out\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut none: std_stacktrace_entry = <std_stacktrace_entry>::default();
    {
        match (({
            let mut __tmp_14 = { std_stacktrace_entry::to_bool(LvalueRef::bind(&raw const none)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_14));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_13,) => {
                (*__tmp_13)
                    .put((std_stacktrace_entry::source_line(LvalueRef::bind(&raw const none))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_16: std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_basic_stacktrace_std_allocator_std_stacktrace_entry__ = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_15 = {
                    ( ( ( std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(& ( * (temporary!(__tmp_16 = <std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() ) ) ) ) , LvalueRef ::bind ( & trace ) , ) ) == ( ( { temporary!(__tmp_18, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(&raw mut __tmp_18) ); std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = <std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() ) ) ) ) , LvalueRef ::bind ( & mut __tmp_18 ) , ) } ) ) ) )
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_15));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_stacktrace_entry {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_stacktrace_entry {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
