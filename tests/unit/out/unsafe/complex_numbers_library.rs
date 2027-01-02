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
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const u16,
    pub __ctype_tolower: *const i32,
    pub __ctype_toupper: *const i32,
    pub __names: [*const libc::c_char; 13],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let base = base.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<libc::c_char> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        object!(position, RandomAccessIterator<libc::c_char>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_0(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_1(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_2, __tmp_4,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_2 ).bind_lvalue_const(), (__tmp_4 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_lock {
    locked_: *mut bool,
}
impl std___cpp2rust_lock {
    pub unsafe fn constructor_1(this: *mut Self, locked: LvalueRef<bool>) {
        let locked = locked.as_ptr() as *mut bool;
        (&raw mut (*this).locked_).write(locked);
        'loop_: while ::libcc2rs::atomic_exchange_unsafe((*this).locked_, true) {
            libc::sched_yield();
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_lock;
        ::libcc2rs::atomic_store_unsafe((*this).locked_, false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_fpos___mbstate_t_ {
    offset_: i64,
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub unsafe fn constructor_2(this: *mut Self, mut offset: i64) {
        (&raw mut (*this).offset_).write(offset);
        (&raw mut (*this).state_).write(<__mbstate_t>::default());
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_fpos___mbstate_t_;
        return (*this).offset_;
    }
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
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
pub unsafe fn __cpp2rust_locale_lock_3() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_4)));
}
pub static mut none_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) - (1) });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_locale_facet {
    pub __vptr: VPtr<std_locale_facet_VTable>,
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_locale_facet, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_locale_facet),
    pub __destroy: unsafe fn(*mut std_locale_facet),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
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
    };
}
impl std_locale_facet {
    unsafe fn delete_virtual(__p: *mut std_locale_facet) {
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_ptr() as *mut std_locale_facet;
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn constructor_2(this: *mut Self, mut references: usize) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        (&raw mut (*this).references_)
            .write(if (references) != (0_usize) { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale_facet;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_locale___category {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_locale_id {
    index_: usize,
    category_: i32,
}
impl std_locale_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut category: std_locale___category) {
        (&raw mut (*this).index_).write(0_usize);
        (&raw mut (*this).category_).write(category.value);
    }
    pub unsafe fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_locale_id;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_13)).prefix_inc();
        }
        return (*this).index_;
    }
    pub unsafe fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_locale_id;
        return (*this).category_;
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        unsafe {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_locale {
    impl__: *mut std___cpp2rust_locale_impl,
}
impl std_locale {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).impl__).write(std::ptr::null_mut());
        let global: *const std_locale = (__cpp2rust_global_locale_14()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
            ))
        );
        (*this).impl__ = (*global).impl__;
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_locale>>) {
        let other = other.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write((*other).impl__);
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).impl__).write(std___cpp2rust_locale_impl::make(name));
    }
    pub unsafe fn constructor_4(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_3(this, (*name).as_ptr());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        mut name: *const libc::c_char,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        {
            temporary!(__tmp_6: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_locale::constructor_3(&raw mut __tmp_6, name)
                )),
                categories,
            )
        };
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_5(this, LvalueRef::bind(other), (*name).as_ptr(), categories);
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let one = one.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write({
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_2(__p, LvalueRef::bind(&(*(*other).impl__)));
            __p
        });
        {
            let _other: *const std___cpp2rust_locale_impl = &(*(*one).impl__);
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(&raw mut (*(*this).impl__)),
                LvalueRef::bind(_other),
                categories,
            )
        };
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_locale>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_locale;
        let other = other.as_ptr() as *const std_locale;
        return !(std_locale::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(other),
        ));
    }
}
impl CopyAssignable for std_locale {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *const std_locale));
        this
    }
}
impl MoveAssignable for std_locale {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *mut std_locale));
        this
    }
}
pub unsafe fn __cpp2rust_is_classic_15(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    return ((*name) == {
        std::slice::from_raw_parts(
            c"C".as_ptr(),
            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec()
    }) || ((*name) == {
        std::slice::from_raw_parts(
            c"POSIX".as_ptr(),
            (0..)
                .take_while(|&i| *(c"POSIX".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()
    });
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_c_locale {
    locale_: *mut __locale_struct,
    old_: *mut __locale_struct,
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut category: i32,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).locale_).write(std::ptr::null_mut());
        (&raw mut (*this).old_).write(uselocale_foreign(std::ptr::null_mut()));
        (&raw mut (*this).is_valid_).write(true);
        if (((*this).old_) == (-1_i64 as *mut __locale_struct))
            && (basic_string_operator_EqualEqual_16(
                (libc::setlocale(category, std::ptr::null())).cast_const(),
                LvalueRef::bind(name),
            ))
        {
            return;
        }
        (*this).locale_ = duplocale_foreign((*this).old_);
        let mut changed: *mut __locale_struct = newlocale_foreign(
            if (category) == (6) {
                ((((((((((((1) << (0)) | ((1) << (1))) | ((1) << (2))) | ((1) << (3)))
                    | ((1) << (4)))
                    | ((1) << (5)))
                    | ((1) << (7)))
                    | ((1) << (8)))
                    | ((1) << (9)))
                    | ((1) << (10)))
                    | ((1) << (11)))
                    | ((1) << (12))
            } else {
                (1) << (category)
            },
            (*name).as_ptr(),
            (*this).locale_,
        );
        (*this).is_valid_ = !((changed).is_null());
        if (*this).is_valid_ {
            (*this).locale_ = changed;
        }
        uselocale_foreign((*this).locale_);
    }
    pub unsafe fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_c_locale;
        return (*this).is_valid_;
    }
}
impl Destructible for std___cpp2rust_c_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_c_locale;
        if !(((*this).locale_).is_null()) {
            uselocale_foreign((*this).old_);
            freelocale_foreign((*this).locale_);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_locale_facet {
    pub facet: *const std_locale_facet,
    pub category: i32,
    pub is_made: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_locale_impl {
    pub references: usize,
    pub is_named: bool,
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    pub names: CxxVector<Vec<libc::c_char>>,
}
impl std___cpp2rust_locale_impl {
    pub unsafe fn constructor_1(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write(true);
        Constructor::construct(&raw mut (*this).facets, (64_usize,));
        Constructor::construct(
            &raw mut (*this).names,
            (7_usize, (name).bind_lvalue_const()),
        );
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write((*other).is_named);
        Constructor::construct(&raw mut (*this).facets, ());
        Constructor::construct(
            &raw mut (*this).names,
            ((&(*other).names).bind_lvalue_const(),),
        );
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
            ))
        );
        CopyAssignable::copy_assign(
            (&mut (*this).facets).bind_lvalue(),
            (&(*other).facets).bind_lvalue_const(),
        )
        .as_ptr();
        {
            let mut __begin2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).begin();
            let mut __end2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut std___cpp2rust_locale_facet = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std___cpp2rust_locale_facet));
                std___cpp2rust_locale_impl::acquire((*it).facet);
            }
        }
    }
    pub unsafe fn acquire(mut facet: *const std_locale_facet) {
        if !((facet).is_null()) {
            {
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release(mut facet: *const std_locale_facet) {
        if (!((facet).is_null()))
            && (({
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
            }) == (0_usize))
        {
            {
                let __p = facet;
                if !__p.is_null() {
                    let __p = __p as *mut std_locale_facet;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub unsafe fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        if (index) >= (((*this).facets).size()) {
            CxxVector::resize(
                (&mut (*this).facets).bind_lvalue(),
                (index).wrapping_add(1_usize),
            );
        }
        std___cpp2rust_locale_impl::acquire(facet);
        let mut old: *const std_locale_facet = (*((*this).facets).element(index)).facet;
        (*((*this).facets).element(index)).facet = facet;
        (*((*this).facets).element(index)).category = category;
        (*((*this).facets).element(index)).is_made = is_made;
        std___cpp2rust_locale_impl::release(old);
    }
    pub unsafe fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        std___cpp2rust_locale_impl::acquire(facet);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
                ))
            );
            if (index) >= (((*this).facets).size()) {
                CxxVector::resize(
                    (&mut (*this).facets).bind_lvalue(),
                    (index).wrapping_add(1_usize),
                );
            }
            if ((*((*this).facets).element(index)).facet).is_null() {
                (*((*this).facets).element(index)).facet = facet;
                (*((*this).facets).element(index)).category = category;
                (*((*this).facets).element(index)).is_made = true;
                return facet;
            }
        }
        std___cpp2rust_locale_impl::release(facet);
        return std___cpp2rust_locale_impl::find(LvalueRef::bind((this).cast_const()), index);
    }
    pub unsafe fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
            ))
        );
        return if (index) < (((*this).facets).size()) {
            (*((*this).facets).element(index)).facet
        } else {
            std::ptr::null()
        };
    }
    pub unsafe fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind(other))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    if (((*((*this).facets).element(i)).category) & (categories)) != (0) {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this),
                            i,
                            std::ptr::null(),
                            0 as i32,
                            false,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < ((copy.facets).size()) {
                'for_body: {
                    if (((*(copy.facets).element(i)).category) & (categories)) != (0) {
                        {
                            let _index: usize = i;
                            let _facet: *const std_locale_facet = (*(copy.facets).element(i)).facet;
                            let _category: i32 = (*(copy.facets).element(i)).category;
                            let _is_made: bool = (*(copy.facets).element(i)).is_made;
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this),
                                _index,
                                _facet,
                                _category,
                                _is_made,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).is_named = ((*this).is_named) && ((*other).is_named);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (6) {
                'for_body: {
                    if ((categories) & ((1) << (i))) != (0) {
                        match (
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                        ) {
                            (__tmp_7, __tmp_8) => {
                                (*__tmp_8) = (*__tmp_7).clone();
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        let mut same: bool = true;
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *const Vec<libc::c_char> =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const Vec<libc::c_char>));
                same = (same) && ((&(*it)) == (&(*((*this).names).element(0_usize))));
            }
        }
        if (!((*this).is_named)) || (same) {
            __return.write(if (*this).is_named {
                (*((*this).names).element(0_usize)).clone()
            } else {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            return;
        }
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (12) {
                'for_body: {
                    if (i) != (0) {
                        {
                            (result).append_chars(&[';' as libc::c_char]);
                        };
                    }
                    {
                        let mut __tmp_9 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_17))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_9, libc::strlen(__tmp_9)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_18))
                                    [(i) as usize]
                            } else {
                                6
                            } as usize))
                            .chars(),
                        );
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    pub unsafe fn make(mut name: *const libc::c_char) -> *mut std___cpp2rust_locale_impl {
        if (name).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(
                        __p,
                        c"locale::locale null not valid".as_ptr(),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
            name,
            (0..).take_while(|&i| *(name).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_text = DestroyGuard::new(&raw mut text);
        let mut impl_: *mut std___cpp2rust_locale_impl = {
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_1(__p, LvalueRef::bind(&text));
            __p
        };
        if (text).len() <= 1 {
            object!(other, Vec<libc::c_char>, |other| {
                temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_10 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_10),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_11 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_11),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                temporary!(
                                    __tmp_13,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_13).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_13,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_19,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_13).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_12, __tmp_14) => {
                                    (*__tmp_14) = std::mem::replace(&mut (*__tmp_12), vec![0]);
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if ((text).find_chars(&['=' as libc::c_char], 0_usize)) != (usize::MAX) {
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (6) {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_15 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_16 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_19,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_16,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_16).add(i) != 0)
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec()
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c"=".as_ptr(),
                                            (0..)
                                                .position(|i| *(c"=".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    }
                                ))
                                .chars(),
                                0_usize,
                            )
                        };
                        if (begin) != (usize::MAX) {
                            begin = ((text).find_chars(&['=' as libc::c_char], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (text).find_chars(&[';' as libc::c_char], begin);
                            {
                                temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    temporary!(
                                        __tmp_18 = {
                                            let __range = (begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(
                                                        if (end) == (usize::MAX) {
                                                            usize::MAX
                                                        } else {
                                                            (end).wrapping_sub(begin)
                                                        },
                                                    ),
                                                    (text).len() - 1,
                                                );
                                            let mut __tmp1 = (text)[__range].to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }
                                    ) as *mut Vec<libc::c_char>,
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_17, __tmp_19) => {
                                        (*__tmp_19) = std::mem::replace(&mut (*__tmp_17), vec![0]);
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match (
                &mut *((*impl_).names).element(0_usize) as *const Vec<libc::c_char>,
                &mut *((*impl_).names).element(6_usize) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_20, __tmp_21) => {
                    (*__tmp_21) = (*__tmp_20).clone();
                }
            };
        }
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut Vec<libc::c_char> = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut Vec<libc::c_char>));
                if __cpp2rust_is_classic_15(LvalueRef::bind(it)) {
                    {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            libc::strlen(c"C".as_ptr()),
                        )
                        .to_vec();
                        __s.push(0);
                        (*it) = __s;
                    };
                } else if {
                    temporary!(__tmp_22: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_22,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_22,
                                6,
                                LvalueRef::bind(it)
                            )
                        ))),
                    )))
                } {
                    {
                        let __p = impl_;
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_runtime_error =
                                Box::leak(Box::new(<std_runtime_error>::zero_init()));
                            std_runtime_error::constructor_2(
                                __p,
                                c"locale::facet::_S_create_c_locale name not valid".as_ptr(),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_exception)
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    unsafe fn environment(
        __return: *mut Vec<libc::c_char>,
        mut variable: *const libc::c_char,
        other: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let other = other.as_ptr() as *const Vec<libc::c_char>;
        let mut value: *const libc::c_char = (libc::getenv(variable)).cast_const();
        __return.write(
            if (!((value).is_null())) && (((*value) as i32) != (('\0' as libc::c_char) as i32)) {
                std::slice::from_raw_parts(
                    value,
                    (0..).take_while(|&i| *(value).add(i) != 0).count() + 1,
                )
                .to_vec()
            } else {
                (*other).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    std___cpp2rust_locale_impl::set(
                        LvalueRef::bind(this),
                        i,
                        std::ptr::null(),
                        0 as i32,
                        false,
                    );
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
    }
}
impl std_locale {
    pub unsafe fn classic() -> LvalueRef<Const<std_locale>> {
        std::cell::LazyCell::force(&*&raw const classic_20);
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_20)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_14() -> LvalueRef<std_locale> {
    std::cell::LazyCell::force(&*&raw const global_21);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_21)),
    );
}
impl Destructible for std_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale;
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl std_locale {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *mut std_locale;
        let other = other.as_ptr() as *const std_locale;
        {
            let __p = &mut (*(*other).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (*this).impl__ = (*other).impl__;
        return LvalueRef::bind(&(*this));
    }
}
impl std_locale {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_locale;
        std___cpp2rust_locale_impl::name(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            __return,
        );
        return;
    }
}
impl std_locale {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_locale>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_locale;
        let other = other.as_ptr() as *const std_locale;
        return (((*this).impl__) == ((*other).impl__))
            || (((*(*this).impl__).is_named)
                && ((*(*other).impl__).is_named)
                && (Cpp17EqualityComparable::is_equal(
                    (&mut (*(*this).impl__).names).bind_lvalue_const(),
                    (&mut (*(*other).impl__).names).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub unsafe fn global(__return: *mut std_locale, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.as_ptr() as *const std_locale;
        let global: *mut std_locale = (__cpp2rust_global_locale_14()).as_ptr() as *mut std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(loc));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_3()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_23,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_23,)
            )) != {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        } {
            {
                temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_24,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_24,)
                    ))
                    .as_ptr(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub unsafe fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return std___cpp2rust_locale_impl::find(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            std_locale_id::__index(LvalueRef::bind(&raw const (*which))),
        );
    }
}
impl std_locale {
    pub unsafe fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: *const std_locale_facet,
    ) {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(__object),
                _index,
                added,
                _category,
                false,
            )
        };
    }
}
impl std_locale {
    pub unsafe fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: *const std_locale_facet,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::add(LvalueRef::bind(__object), _index, made, _category)
        };
    }
}
impl std_locale {
    pub unsafe fn __name_of(
        this: LvalueRef<Const<Self>>,
        mut category: i32,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_locale;
        let mut index: i32 = 0;
        'loop_: while ((category) >> (index)) != (1) {
            index.prefix_inc();
        }
        return LvalueRef::bind(&(*((*(*this).impl__).names).element(index as usize)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_ctype_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 1 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_15(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_ctype_char_ = Box::leak(Box::new(<std_ctype_char_>::zero_init()));
                std_ctype_char_::constructor_1(__p, std::ptr::null(), false, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_ctype_byname_char_ =
                    Box::leak(Box::new(<std_ctype_byname_char_>::zero_init()));
                std_ctype_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_ctype_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_numpunct_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_numpunct_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_numpunct_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 2 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_15(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_numpunct_char_ =
                    Box::leak(Box::new(<std_numpunct_char_>::zero_init()));
                std_numpunct_char_::constructor_1(__p, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_numpunct_byname_char_ =
                    Box::leak(Box::new(<std_numpunct_byname_char_>::zero_init()));
                std_numpunct_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_numpunct_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  = Box::leak(Box::new(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ >::zero_init())); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  = Box::leak(Box::new(<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ >::zero_init())); std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
pub unsafe fn __cpp2rust_find_facet_22(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_23))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_23))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_ctype_char_>()) as *const std_ctype_char_
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_24(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_25))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_25))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(
                __p,
                ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >(),
            )
                as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_26(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_27))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_27))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_numpunct_char_>()) as *const std_numpunct_char_
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_28(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_29))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_29))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(
                __p,
                ::std::any::TypeId::of::<
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                >(),
            )
                as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___
        }
    };
}
pub unsafe fn use_facet_30(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_22(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_31(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_24(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_32(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_26(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_33(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_28(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
static mut locked_4: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_13: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_17: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
            c"LC_PAPER".as_ptr(),
            c"LC_NAME".as_ptr(),
            c"LC_ADDRESS".as_ptr(),
            c"LC_TELEPHONE".as_ptr(),
            c"LC_MEASUREMENT".as_ptr(),
            c"LC_IDENTIFICATION".as_ptr(),
        ]
    });
static mut order_18: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_19: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
        ]
    });
static mut classic_20: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_20),
            ))
        });
        __static
    }
});
static mut global_21: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_2(
                &raw mut *__v,
                LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_21),
            ))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((generic_category_34()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_34()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_25: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_25 = make_error_code_35(e,)))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((system_category_36()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_36()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_37(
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
            temporary!(__tmp_26: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_26 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_37(LvalueRef::bind(&mut __tmp_26), LvalueRef::bind(condition))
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_27 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_27,
                (0..).take_while(|&i| *(__tmp_27).add(i) != 0).count() + 1,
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_28 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_28,
                (0..).take_while(|&i| *(__tmp_28).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_34()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_34() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_38);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_38)).__base);
}
pub unsafe fn system_category_36() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_39);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_39)).__base);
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
            temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_29,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_29,)
                )),
            )
        };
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
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_30 = {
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
                                __tmp_31,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_31,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_32 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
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
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_38: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_38),
                ))
            });
            __static
        }
    });
static mut category_39: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_39),
                ))
            });
            __static
        }
    });
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub unsafe fn operator_bitand_40(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_41(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_42(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_43(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_41(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_35, __tmp_34) => {
                __tmp_34.write(__tmp_35);
                __tmp_34
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_44(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_40(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_37, __tmp_36) => {
                __tmp_36.write(__tmp_37);
                __tmp_36
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub unsafe fn operator_bitand_45(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_46(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub unsafe fn operator_bitand_47(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_48(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitnot_49(mut a: std__Ios_Iostate) -> std__Ios_Iostate {
    return (!(a as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_50(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_48(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_39, __tmp_38) => {
                __tmp_38.write(__tmp_39);
                __tmp_38
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_iostream_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_iostream_category,
                __base
            )
                as *const std___cpp2rust_iostream_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_iostream_category,
                    __base
                ) as *const std___cpp2rust_iostream_category),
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
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_iostream_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_iostream_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_iostream_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_iostream_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        return c"iostream".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        __return.write({
            let mut __tmp_40 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_40,
                (0..).take_while(|&i| *(__tmp_40).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub unsafe fn iostream_category_51() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_52);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_52)).__base);
}
pub unsafe fn make_error_code_35(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_51()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_stream_word {
    pub index: i32,
    pub number: i64,
    pub pointer: *mut ::libc::c_void,
    pub next: *mut std___cpp2rust_stream_word,
}
pub static mut boolalpha_53: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_54: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_55: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_56: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_57: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_58: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_59: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_60: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_61: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_62: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_63: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_64: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_65: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_66: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_67: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_68: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_41(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_41(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_69: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_41(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_41(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_70: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_41(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_71: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_72: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_73: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_74: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_75: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_76: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_77: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_78: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_79: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_80: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_81: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_82: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_83: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_84: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_end });
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_ios_base_failure {
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return (base_ptr!(__p, __base) as *mut std_system_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base.__base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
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
impl std_ios_base_failure {
    unsafe fn delete_virtual(__p: *mut std_ios_base_failure) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_ptr() as *mut std_ios_base_failure;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub unsafe fn constructor_1(
        this: *mut Self,
        message: LvalueRef<Const<Vec<libc::c_char>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.as_ptr() as *const Vec<libc::c_char>;
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_2(&raw mut (*this).__base, *code, LvalueRef::bind(message));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut message: *const libc::c_char,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_3(&raw mut (*this).__base, *code, message);
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.as_ptr() as *const std_ios_base_failure;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_ptr() as *mut std_ios_base_failure;
        std_system_error::constructor_9(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_ios_base_Init {
    __empty: EmptyObject,
}
impl std_ios_base_Init {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Destructible for std_ios_base_Init {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base_Init;
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        unsafe {
            std_ios_base_Init {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ios_base___callback {
    pub function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    pub index: i32,
    pub next: *mut std_ios_base___callback,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ios_base {
    pub __vptr: VPtr<std_ios_base_VTable>,
    flags_: std__Ios_Fmtflags,
    precision_: isize,
    width_: isize,
    state_: std__Ios_Iostate,
    exceptions_: std__Ios_Iostate,
    callbacks_: *mut std_ios_base___callback,
    words_: *mut std___cpp2rust_stream_word,
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ios_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_ios_base),
    pub __destroy: unsafe fn(*mut std_ios_base),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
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
    };
}
impl std_ios_base {
    unsafe fn delete_virtual(__p: *mut std_ios_base) {
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_ptr() as *mut std_ios_base;
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub unsafe fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).flags_;
    }
    pub unsafe fn flags_5(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = flags;
        return old;
    }
    pub unsafe fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitor_assign_43(LvalueRef::bind(_a), flags)
        };
        return old;
    }
    pub unsafe fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = (*this).flags_;
                operator_bitand_40(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_42(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_40(_a, mask)
            };
            operator_bitor_41(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_44(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_42(_a)
            })
        };
    }
    pub unsafe fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).precision_;
    }
    pub unsafe fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).precision_;
        (*this).precision_ = precision;
        return old;
    }
    pub unsafe fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).width_;
    }
    pub unsafe fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).width_;
        (*this).width_ = width;
        return old;
    }
    pub unsafe fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_85);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_85)) = sync;
        return old;
    }
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        let loc = loc.as_ptr() as *const std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(&raw mut (*this).locale_),
            LvalueRef::bind(loc),
        );
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_imbue_event);
        _returned_old.release();
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_ios_base;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        return;
    }
    pub unsafe fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *const std_ios_base;
        return LvalueRef::bind(&(*this).locale_);
    }
    pub unsafe fn xalloc() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_86)).postfix_inc();
    }
    pub unsafe fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).number);
    }
    pub unsafe fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<*mut ::libc::c_void> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).pointer);
    }
    pub unsafe fn register_callback(
        this: LvalueRef<Self>,
        mut function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        (*this).callbacks_ = Box::leak(Box::new(std_ios_base___callback {
            function: function,
            index: index,
            next: (*this).callbacks_,
        })) as *mut std_ios_base___callback;
    }
    unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        (&raw mut (*this).flags_).write({
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_41(_a, 2 as std__Ios_Fmtflags)
        });
        (&raw mut (*this).precision_).write(6_isize);
        (&raw mut (*this).width_).write(0_isize);
        (&raw mut (*this).state_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).exceptions_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).callbacks_).write(std::ptr::null_mut());
        (&raw mut (*this).words_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    unsafe fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std_ios_base___callback = (*this).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        let _arg2: i32 = (*it).index;
                        ((*it).function).unwrap()(event, LvalueRef::bind(&mut (*this)), _arg2)
                    };
                }
                it = (*it).next;
            }
        }
    }
    unsafe fn __forget(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base;
        'loop_: while !(((*this).callbacks_).is_null()) {
            let mut next: *mut std_ios_base___callback = (*(*this).callbacks_).next;
            {
                let __p = (*this).callbacks_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).callbacks_ = next;
        }
        'loop_: while !(((*this).words_).is_null()) {
            let mut next: *mut std___cpp2rust_stream_word = (*(*this).words_).next;
            {
                let __p = (*this).words_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).words_ = next;
        }
    }
    unsafe fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_ptr() as *mut std_ios_base;
        if ((index) < (0)) || ((index) == (2147483647)) {
            let word: *mut std___cpp2rust_stream_word =
                (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                    as *mut std___cpp2rust_stream_word;
            (*word).number = 0_i64;
            (*word).pointer = std::ptr::null_mut();
            {
                let _a: *mut std__Ios_Iostate = &mut (*this).state_;
                operator_bitor_assign_50(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_47(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_41: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_41,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_41,
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
        }
    }
    unsafe fn __word(
        this: LvalueRef<Self>,
        mut index: i32,
    ) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std___cpp2rust_stream_word = (*this).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if ((*it).index) == (index) {
                        return LvalueRef::bind(&mut (*it));
                    }
                }
                it = (*it).next;
            }
        }
        (*this).words_ = Box::leak(Box::new(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: std::ptr::null_mut(),
            next: (*this).words_,
        })) as *mut std___cpp2rust_stream_word;
        return LvalueRef::bind(&mut (*(*this).words_));
    }
    unsafe fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *const std_ios_base;
        std_ios_base::__forget(LvalueRef::bind(this));
        let mut last: *mut *mut std_ios_base___callback =
            &mut (*this).callbacks_ as *mut *mut std_ios_base___callback;
        {
            let mut it: *mut std_ios_base___callback = (*other).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    (*last) = Box::leak(Box::new(std_ios_base___callback {
                        function: ((*it).function),
                        index: (*it).index,
                        next: std::ptr::null_mut(),
                    })) as *mut std_ios_base___callback;
                    last = &mut (*(*last)).next as *mut *mut std_ios_base___callback;
                }
                it = (*it).next;
            }
        }
        {
            let mut it: *mut std___cpp2rust_stream_word = (*other).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: *mut std___cpp2rust_stream_word =
                        (std_ios_base::__word(LvalueRef::bind(this), (*it).index)).as_ptr()
                            as *mut std___cpp2rust_stream_word;
                    (*word).number = (*it).number;
                    (*word).pointer = (*it).pointer;
                }
                it = (*it).next;
            }
        }
        (*this).flags_ = (*other).flags_;
        (*this).precision_ = (*other).precision_;
        (*this).width_ = (*other).width_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
    }
    unsafe fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *mut std_ios_base;
        swap(
            (&mut (*this).flags_).bind_lvalue(),
            (&mut (*other).flags_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            (&mut (*this).state_).bind_lvalue(),
            (&mut (*other).state_).bind_lvalue(),
        );
        swap(
            (&mut (*this).exceptions_).bind_lvalue(),
            (&mut (*other).exceptions_).bind_lvalue(),
        );
        swap(
            (&mut (*this).callbacks_).bind_lvalue(),
            (&mut (*other).callbacks_).bind_lvalue(),
        );
        swap(
            (&mut (*this).words_).bind_lvalue(),
            (&mut (*other).words_).bind_lvalue(),
        );
        swap(
            (&mut (*this).locale_).bind_lvalue(),
            (&mut (*other).locale_).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_erase_event);
        std_ios_base::__forget(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut category_52: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_52),
                ))
            });
            __static
        }
    });
static mut synced_85: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_86: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    eback_: *mut libc::c_char,
    gptr_: *mut libc::c_char,
    egptr_: *mut libc::c_char,
    pbase_: *mut libc::c_char,
    pptr_: *mut libc::c_char,
    epptr_: *mut libc::c_char,
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_basic_streambuf_char__std_char_traits_char__,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub __destroy: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub imbue: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__,
    pub seekoff: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> isize,
    pub underflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *const libc::c_char,
        isize,
    ) -> isize,
    pub overflow:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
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
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
        };
    pub unsafe fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .imbue;
        __f(this, __a0)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .setbuf;
        __f(this, __a0, __a1)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekpos;
        __f(this, __a0, __a1)
    }
    pub unsafe fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .sync;
        __f(this)
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .showmanyc;
        __f(this)
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsgetn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .underflow;
        __f(this)
    }
    pub unsafe fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .uflow;
        __f(this)
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .pbackfail;
        __f(this, __a0)
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsputn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_streambuf_char__std_char_traits_char__) {
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub unsafe fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if {
            temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_42 = std_basic_streambuf_char__std_char_traits_char__::sbumpc(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_43 = char_traits_eof_87() as i32);
                char_traits_eq_int_type_88(
                    LvalueRef::bind(&mut __tmp_42),
                    LvalueRef::bind(&mut __tmp_43),
                )
            }
        } {
            char_traits_eof_87() as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(this))
        };
    }
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: i32 = char_traits_to_int_type_89(LvalueRef::bind(&(*(*this).gptr_))) as i32;
            (*this).gptr_.prefix_inc();
            return c;
        }
        return std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if ((*this).gptr_) != ((*this).egptr_) {
            char_traits_to_int_type_89(LvalueRef::bind(&(*(*this).gptr_))) as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
                this,
            ))
        };
    }
    pub unsafe fn sputbackc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if (((*this).gptr_) == ((*this).eback_))
            || (!(char_traits_eq_90(
                LvalueRef::bind(&c),
                LvalueRef::bind(&(*(*this).gptr_.offset((-1_i32) as isize))),
            )))
        {
            return std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
                LvalueRef::bind(this),
                char_traits_to_int_type_89(LvalueRef::bind(&c)) as i32,
            );
        }
        (*this).gptr_.prefix_dec();
        return char_traits_to_int_type_89(LvalueRef::bind(&(*(*this).gptr_))) as i32;
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_89(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_89(LvalueRef::bind(&c)) as i32,
        );
    }
    pub unsafe fn sputn(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write(std::ptr::null_mut());
        (&raw mut (*this).gptr_).write(std::ptr::null_mut());
        (&raw mut (*this).egptr_).write(std::ptr::null_mut());
        (&raw mut (*this).pbase_).write(std::ptr::null_mut());
        (&raw mut (*this).pptr_).write(std::ptr::null_mut());
        (&raw mut (*this).epptr_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write((*other).eback_);
        (&raw mut (*this).gptr_).write((*other).gptr_);
        (&raw mut (*this).egptr_).write((*other).egptr_);
        (&raw mut (*this).pbase_).write((*other).pbase_);
        (&raw mut (*this).pptr_).write((*other).pptr_);
        (&raw mut (*this).epptr_).write((*other).epptr_);
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*other).locale_));
    }
    unsafe fn eback(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).eback_;
    }
    unsafe fn gptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).gptr_;
    }
    unsafe fn egptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).egptr_;
    }
    unsafe fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).gptr_ = ((*this).gptr_).wrapping_add(n as usize);
    }
    unsafe fn setg(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut next: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = begin;
        (*this).gptr_ = next;
        (*this).egptr_ = end;
    }
    unsafe fn pbase(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pbase_;
    }
    unsafe fn pptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pptr_;
    }
    unsafe fn epptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).epptr_;
    }
    unsafe fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pptr_ = ((*this).pptr_).wrapping_add(n as usize);
    }
    unsafe fn setp(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pbase_ = begin;
        (*this).pptr_ = begin;
        (*this).epptr_ = end;
    }
    unsafe fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let _a0 = _a0.as_ptr() as *const std_locale;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: *mut libc::c_char,
        mut _a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return this;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0_isize;
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut read: isize = 0_isize;
        'loop_: while (read) < (n) {
            let mut available: isize = (((*this).egptr_ as usize)
                .wrapping_sub((*this).gptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (read)) {
                    available
                } else {
                    (n) - (read)
                };
                char_traits_copy_91(
                    chars.offset((read) as isize),
                    ((*this).gptr_).cast_const(),
                    count as usize,
                );
                (*this).gptr_ = ((*this).gptr_).wrapping_add(count as usize);
                read += count;
                continue 'loop_;
            }
            let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(
                LvalueRef::bind(this),
            );
            if {
                temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_44 = char_traits_eof_87() as i32);
                    char_traits_eq_int_type_88(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_44))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_92(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_87() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_45 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_46 = char_traits_eof_87() as i32);
                char_traits_eq_int_type_88(
                    LvalueRef::bind(&mut __tmp_45),
                    LvalueRef::bind(&mut __tmp_46),
                )
            }
        } {
            return char_traits_eof_87() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_89(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_87() as i32;
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut written: isize = 0_isize;
        'loop_: while (written) < (n) {
            let mut available: isize = (((*this).epptr_ as usize)
                .wrapping_sub((*this).pptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (written)) {
                    available
                } else {
                    (n) - (written)
                };
                char_traits_copy_91(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_47 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_89(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_48 = char_traits_eof_87() as i32);
                    char_traits_eq_int_type_88(
                        LvalueRef::bind(&mut __tmp_47),
                        LvalueRef::bind(&mut __tmp_48),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_87() as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = (*other).eback_;
        (*this).gptr_ = (*other).gptr_;
        (*this).egptr_ = (*other).egptr_;
        (*this).pbase_ = (*other).pbase_;
        (*this).pptr_ = (*other).pptr_;
        (*this).epptr_ = (*other).epptr_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub __vptr: VPtr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable>,
    eback_: *mut i32,
    gptr_: *mut i32,
    egptr_: *mut i32,
    pbase_: *mut i32,
    pptr_: *mut i32,
    epptr_: *mut i32,
    locale_: std_locale,
}
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
    pub __destroy: unsafe fn(*mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
    pub imbue: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *mut i32,
        isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    pub seekoff: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> i32,
    pub showmanyc:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> isize,
    pub xsgetn: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *mut i32,
        isize,
    ) -> isize,
    pub underflow:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub uflow: unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub pbackfail:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
    pub xsputn: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *const i32,
        isize,
    ) -> isize,
    pub overflow:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>(
                c"St15basic_streambufIwSt11char_traitsIwEE",
            ),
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
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
        };
    pub unsafe fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .imbue;
        __f(this, __a0)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *mut i32,
        __a1: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .setbuf;
        __f(this, __a0, __a1)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .seekpos;
        __f(this, __a0, __a1)
    }
    pub unsafe fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .sync;
        __f(this)
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .showmanyc;
        __f(this)
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *mut i32,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .xsgetn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .underflow;
        __f(this)
    }
    pub unsafe fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .uflow;
        __f(this)
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .pbackfail;
        __f(this, __a0)
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *const i32,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .xsputn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__) {
        let __p = __p as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __p = __p as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: u32 = char_traits_to_int_type_93(LvalueRef::bind(&(*(*this).gptr_))) as u32;
            (*this).gptr_.prefix_inc();
            return c;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn sgetc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return if ((*this).gptr_) != ((*this).egptr_) {
            char_traits_to_int_type_93(LvalueRef::bind(&(*(*this).gptr_))) as u32
        } else {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                LvalueRef::bind(this),
            )
        };
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: i32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_93(LvalueRef::bind(&c)) as u32;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_93(LvalueRef::bind(&c)) as u32,
        );
    }
    unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write(std::ptr::null_mut());
        (&raw mut (*this).gptr_).write(std::ptr::null_mut());
        (&raw mut (*this).egptr_).write(std::ptr::null_mut());
        (&raw mut (*this).pbase_).write(std::ptr::null_mut());
        (&raw mut (*this).pptr_).write(std::ptr::null_mut());
        (&raw mut (*this).epptr_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write((*other).eback_);
        (&raw mut (*this).gptr_).write((*other).gptr_);
        (&raw mut (*this).egptr_).write((*other).egptr_);
        (&raw mut (*this).pbase_).write((*other).pbase_);
        (&raw mut (*this).pptr_).write((*other).pptr_);
        (&raw mut (*this).epptr_).write((*other).epptr_);
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*other).locale_));
    }
    unsafe fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let _a0 = _a0.as_ptr() as *const std_locale;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return this;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return 0;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return 0_isize;
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut i32, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let mut read: isize = 0_isize;
        'loop_: while (read) < (n) {
            let mut available: isize = (((*this).egptr_ as usize)
                .wrapping_sub((*this).gptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (read)) {
                    available
                } else {
                    (n) - (read)
                };
                char_traits_copy_94(
                    chars.offset((read) as isize),
                    ((*this).gptr_).cast_const(),
                    count as usize,
                );
                (*this).gptr_ = ((*this).gptr_).wrapping_add(count as usize);
                read += count;
                continue 'loop_;
            }
            let mut c: u32 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
                LvalueRef::bind(this),
            );
            if {
                temporary!(__tmp_49: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_49 = char_traits_eof_95() as u32);
                    char_traits_eq_int_type_96(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_49))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_97(LvalueRef::bind(&c)) as i32;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_95() as u32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if {
            temporary!(__tmp_50: u32 = ZeroInitialization::zero_init());
            temporary!(__tmp_51: u32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_50 =
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                            LvalueRef::bind(this),
                        )
                );
                temporary!(__tmp_51 = char_traits_eof_95() as u32);
                char_traits_eq_int_type_96(
                    LvalueRef::bind(&mut __tmp_50),
                    LvalueRef::bind(&mut __tmp_51),
                )
            }
        } {
            return char_traits_eof_95() as u32;
        }
        let mut c: u32 = char_traits_to_int_type_93(LvalueRef::bind(&(*(*this).gptr_))) as u32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_95() as u32;
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const i32, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let mut written: isize = 0_isize;
        'loop_: while (written) < (n) {
            let mut available: isize = (((*this).epptr_ as usize)
                .wrapping_sub((*this).pptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (written)) {
                    available
                } else {
                    (n) - (written)
                };
                char_traits_copy_94(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_52: u32 = ZeroInitialization::zero_init());
                temporary!(__tmp_53: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_52 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual ( LvalueRef::bind(this ) ,   char_traits_to_int_type_93 ( LvalueRef ::bind ( & ( * chars . offset ( ( written ) as isize ) ) ) , ) as u32   , ) );
                    temporary!(__tmp_53 = char_traits_eof_95() as u32);
                    char_traits_eq_int_type_96(
                        LvalueRef::bind(&mut __tmp_52),
                        LvalueRef::bind(&mut __tmp_53),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_95() as u32;
    }
}
impl Destructible for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (*this).eback_ = (*other).eback_;
        (*this).gptr_ = (*other).gptr_;
        (*this).egptr_ = (*other).egptr_;
        (*this).pbase_ = (*other).pbase_;
        (*this).pptr_ = (*other).pptr_;
        (*this).epptr_ = (*other).epptr_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char____proxy {
    value_: libc::c_char,
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
}
impl std_istreambuf_iterator_char____proxy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut value: libc::c_char,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).buffer_).write(buffer);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        (&raw mut (*this).buffer_).write(std_basic_ios_char__std_char_traits_char__::rdbuf_16(
            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
        ));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        )) as libc::c_char;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        return {
            let mut __v: std_istreambuf_iterator_char____proxy = ZeroInitialization::zero_init();
            std_istreambuf_iterator_char____proxy::constructor_1(
                &raw mut __v,
                std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                    &raw mut (*(*this).buffer_),
                )) as libc::c_char,
                (*this).buffer_,
            );
            __v
        };
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
            this,
        )) as i32)
            == (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                &raw const (*other),
            )) as i32);
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (((*this).buffer_).is_null())
            || ((std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                &raw mut (*(*this).buffer_),
            ))) == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_istreambuf_iterator_char__std_char_traits_char__ {
                buffer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_wchar_t____proxy {
    value_: i32,
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
}
impl std_istreambuf_iterator_wchar_t____proxy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut value: i32,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).buffer_).write(buffer);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
}
impl std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        )) as i32;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_wchar_t____proxy {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return {
            let mut __v: std_istreambuf_iterator_wchar_t____proxy = ZeroInitialization::zero_init();
            std_istreambuf_iterator_wchar_t____proxy::constructor_1(
                &raw mut __v,
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
                    &raw mut (*(*this).buffer_),
                )) as i32,
                (*this).buffer_,
            );
            __v
        };
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    ) -> bool {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        let other =
            other.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return (std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
            LvalueRef::bind(this),
        ) as i32)
            == (std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
                LvalueRef::bind(&raw const (*other)),
            ) as i32);
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return (((*this).buffer_).is_null())
            || ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
                &raw mut (*(*this).buffer_),
            ))) == (-1_i32 as u32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_eq_98(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    return std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_eq_99(
    a: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    return std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_ne_100(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    return !(std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
pub unsafe fn operator_ne_101(
    a: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    return !(std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).buffer_).write(std_basic_ios_char__std_char_traits_char__::rdbuf_16(
            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
        ));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: libc::c_char,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        if (!((*this).failed_))
            && ((std_basic_streambuf_char__std_char_traits_char__::sputc(
                LvalueRef::bind(&raw mut (*(*this).buffer_)),
                value,
            )) == (-1_i32 as i32))
        {
            (*this).failed_ = true;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_ostreambuf_iterator_char__std_char_traits_char__;
        return (*this).failed_;
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub static mut upper_102: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_103: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_104: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_105: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_106: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_107: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_108: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_109: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_110: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_111: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_112: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_113: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ctype_base {
    __empty: EmptyObject,
}
impl std_ctype_base {
    pub unsafe fn __classic_mask(mut c: i32) -> u16 {
        if ((c) >= (('a' as libc::c_char) as i32)) && ((c) <= (('z' as libc::c_char) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('f' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('A' as libc::c_char) as i32)) && ((c) <= (('Z' as libc::c_char) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('F' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('0' as libc::c_char) as i32)) && ((c) <= (('9' as libc::c_char) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == ((' ' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == (('\t' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if ((c) >= (('\n' as libc::c_char) as i32)) && ((c) <= (('\r' as libc::c_char) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if (((c) >= (0)) && ((c) < ((' ' as libc::c_char) as i32))) || ((c) == (127)) {
            return 2 as u16;
        }
        return if ((c) > ((' ' as libc::c_char) as i32)) && ((c) < (127)) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_ctype_table {
    pub masks: [u16; 256],
}
impl std___cpp2rust_ctype_table {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).masks).write([0_u16; 256]);
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    (*this).masks[(c) as usize] = std_ctype_base::__classic_mask(c);
                }
                c.prefix_inc();
            }
        }
    }
    pub unsafe fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_ctype_table;
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    (*this).masks[(c) as usize] = mask as u16;
                }
                c.prefix_inc();
            }
        }
    }
}
pub static mut table_size_114: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 256_usize });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_char_ {
    pub __base_1: EmptyBase<std_ctype_base>,
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_ctype_char__VTable>,
    table_: *const u16,
    owned_: *const u16,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ctype_char_, ::std::any::TypeId) -> *mut (),
    pub do_toupper_17: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_toupper_18: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_tolower_19: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_tolower_20: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_widen_21: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_widen_22: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
    pub do_narrow_23:
        unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char, libc::c_char) -> libc::c_char,
    pub do_narrow_24: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_char_::do_toupper_17(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_char_::do_tolower_19(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_17_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_17;
        __f(this, __a0)
    }
    pub unsafe fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_tolower_19_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_19;
        __f(this, __a0)
    }
    pub unsafe fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_widen_21_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_21;
        __f(this, __a0)
    }
    pub unsafe fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_narrow_23_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
        __a1: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: libc::c_char,
        __a3: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut table: *const u16,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        (&raw mut (*this).table_).write(if !((table).is_null()) {
            table
        } else {
            std_ctype_char_::classic_table()
        });
        (&raw mut (*this).owned_).write(if (!((table).is_null())) && (del) {
            table
        } else {
            std::ptr::null()
        });
    }
    pub unsafe fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (((*(*this).table_.offset((c as u8) as isize)) as i32) & (kinds as i32)) != (0);
    }
    pub unsafe fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut kinds: *mut u16,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*kinds) = *(*this).table_.offset(((*begin) as u8) as isize);
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub unsafe fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (!(std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin)))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn toupper_6(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn tolower_8(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn widen_10(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this), begin, end, to);
    }
    pub unsafe fn narrow_12(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut other: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), c, other);
    }
    pub unsafe fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_24_virtual(LvalueRef::bind(this), begin, end, other, to);
    }
    pub unsafe fn table(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (*this).table_;
    }
    pub unsafe fn classic_table() -> *const u16 {
        std::cell::LazyCell::force(&*&raw const table_115);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_115))
            .masks
            .as_ptr();
    }
    unsafe fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            (((c as i32) - (('a' as libc::c_char) as i32)) + (('A' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32))
        {
            (((c as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), *begin);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_narrow_23(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut _a1: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), *begin, other);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn __use_table(this: LvalueRef<Self>, mut table: *const u16) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (*this).table_ = table;
    }
}
impl Destructible for std_ctype_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !(((*this).owned_).is_null()) {
            {
                let __p = (*this).owned_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    ) as *const [u16]
                        as *mut [u16]))
                }
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut id_23: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (1 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_byname_char_ {
    pub __base: std_ctype_char_,
    name_: Vec<libc::c_char>,
    is_classic_: bool,
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return (base_ptr!(__p, __base) as *mut std_ctype_char_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base.__base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_ctype_byname_char_, __base) as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
    pub unsafe fn do_tolower_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut references: usize,
    ) {
        {
            temporary!(__tmp_54: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_54 = std::slice::from_raw_parts(
                        name,
                        (0..).take_while(|&i| *(name).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                references,
            )
        };
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_ctype_char_::constructor_1(
            &raw mut (*this).__base,
            std::ptr::null(),
            false,
            references,
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        (&raw mut (*this).name_).write((*name).clone());
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_15(LvalueRef::bind(name)));
        std___cpp2rust_ctype_table::constructor_1(&raw mut (*this).masks_);
        if !((*this).is_classic_) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
            );
            std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(&raw mut (*this).masks_));
            {
                let _table: *const u16 = ((*this).masks_.masks.as_mut_ptr()).cast_const();
                std_ctype_char_::__use_table(LvalueRef::bind(&raw mut (*this).__base), _table)
            };
        }
    }
    unsafe fn do_toupper(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_toupper_17(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return ({
            let mut __tmp_55 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_55)) {
                ((__tmp_55) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_55
            }
        }) as libc::c_char;
    }
    unsafe fn do_tolower(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_tolower_19(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as libc::c_char;
    }
}
impl Destructible for std_ctype_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_widen_116(
    __return: *mut Vec<libc::c_char>,
    mut text: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = vec![0];
    let _dtor_result = DestroyGuard::new(&raw mut result);
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            {
                let mut __tmp_56 = { (*text) as libc::c_char };
                (result).pop();
                (result).push(__tmp_56);
                (result).push(0)
            };
        }
        text.prefix_inc();
    }
    __return.write(std::mem::replace(&mut result, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_from_locale_117(
    mut text: *const libc::c_char,
    result: LvalueRef<Vec<libc::c_char>>,
) {
    let result = result.as_ptr() as *mut Vec<libc::c_char>;
    {
        let mut __s = ::std::slice::from_raw_parts(text, libc::strlen(text)).to_vec();
        __s.push(0);
        (*result) = __s;
    };
}
pub unsafe fn __cpp2rust_character_118(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_117(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_119(
    __return: *mut Vec<libc::c_char>,
    mut grouping: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = std::slice::from_raw_parts(
        grouping,
        (0..).take_while(|&i| *(grouping).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_result = DestroyGuard::new(&raw mut result);
    __return.write(
        if (!((result).len() <= 1))
            && (((result[0_usize] as i32) <= (0)) || ((result[0_usize] as i32) == (127)))
        {
            vec![0]
        } else {
            (result).clone()
        },
    );
    return;
}
pub static mut id_27: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_char_ {
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_numpunct_char__VTable>,
    point_: libc::c_char,
    separator_: libc::c_char,
    grouping_: Vec<libc::c_char>,
}
pub struct std_numpunct_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_numpunct_char_, ::std::any::TypeId) -> *mut (),
    pub do_decimal_point: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_thousands_sep: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_grouping: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_truename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_falsename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
}
impl std_numpunct_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
    pub unsafe fn do_decimal_point_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub unsafe fn do_thousands_sep_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub unsafe fn do_grouping_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_grouping;
        __f(this, __a0)
    }
    pub unsafe fn do_truename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_truename;
        __f(this, __a0)
    }
    pub unsafe fn do_falsename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        (&raw mut (*this).point_).write('.' as libc::c_char);
        (&raw mut (*this).separator_).write(',' as libc::c_char);
        (&raw mut (*this).grouping_).write(vec![0]);
    }
    pub unsafe fn decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_falsename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    unsafe fn do_decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).point_;
    }
    unsafe fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).separator_;
    }
    unsafe fn do_grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __return.write(((*this).grouping_).clone());
        return;
    }
    unsafe fn do_truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_116(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_116(__return, c"false".as_ptr());
        return;
    }
}
impl Destructible for std_numpunct_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).grouping_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_byname_char_ {
    pub __base: std_numpunct_char_,
}
impl std_numpunct_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return (base_ptr!(__p, __base) as *mut std_numpunct_char_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
}
impl std_numpunct_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_byname_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_numpunct_char_::constructor_1(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !(__cpp2rust_is_classic_15(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_118(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_118(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_57,
                                __cpp2rust_grouping_119(
                                    &raw mut __tmp_57,
                                    (libc::nl_langinfo((65538_u32) as i32)).cast_const(),
                                )
                            ))),
                            vec![0],
                        );
                    }
                };
            }
        }
    }
}
impl Destructible for std_numpunct_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_has_groups_120(grouping: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    return (!((*grouping).len() <= 1))
        && (((&(*grouping))[0_usize] as i32) > (0))
        && (((&(*grouping))[0_usize] as i32) != (127));
}
pub unsafe fn __cpp2rust_group_121(
    __return: *mut Vec<libc::c_char>,
    digits: LvalueRef<Const<Vec<libc::c_char>>>,
    mut separator: libc::c_char,
    grouping: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let digits = digits.as_ptr() as *const Vec<libc::c_char>;
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    if (*grouping).len() <= 1 {
        __return.write((*digits).clone());
        return;
    }
    let mut reversed: Vec<libc::c_char> = vec![0];
    let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize = (*digits).len() - 1;
        'loop_: while (i) > (0_usize) {
            'for_body: {
                let mut size: libc::c_char = (&(*grouping))[group];
                if ((size as i32) > (0)) && ((size as i32) != (127)) && ((count) == (size as i32)) {
                    {
                        (reversed).pop();
                        (reversed).push(separator);
                        (reversed).push(0)
                    };
                    count = 0;
                    if ((group).wrapping_add(1_usize)) < ((*grouping).len() - 1) {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_58 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_58);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_59: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_122 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_59 = CxxAllocator::zero_init());
            basic_string_construct_124(__return, _first, _last, LvalueRef::bind(&mut __tmp_59))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_check_groups_125(
    sizes: LvalueRef<Const<CxxVector<i32>>>,
    grouping: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let sizes = sizes.as_ptr() as *const CxxVector<i32>;
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    let mut group: usize = 0_usize;
    {
        let mut i: usize = (*sizes).size();
        'loop_: while (i) > (0_usize) {
            'for_body: {
                let mut size: libc::c_char = (&(*grouping))[group];
                if ((size as i32) <= (0)) || ((size as i32) == (127)) {
                    return (i) == (1_usize);
                }
                if if (i) == (1_usize) {
                    (*(*sizes).element(0_usize)) > (size as i32)
                } else {
                    (*(*sizes).element((i).wrapping_sub(1_usize))) != (size as i32)
                } {
                    return false;
                }
                if ((group).wrapping_add(1_usize)) < ((*grouping).len() - 1) {
                    group.prefix_inc();
                }
            }
            i.prefix_dec();
        }
    }
    return true;
}
pub unsafe fn __cpp2rust_put_126(
    mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
    stream: LvalueRef<std_ios_base>,
    mut fill: libc::c_char,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut prefix: usize,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let stream = stream.as_ptr() as *mut std_ios_base;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    let mut width: isize = std_ios_base::width_11(LvalueRef::bind(&raw const (*stream)));
    let mut padding: usize = if (width) > (((*text).len() - 1) as isize) {
        (width as usize).wrapping_sub((*text).len() - 1)
    } else {
        0_usize
    };
    std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), 0_isize);
    let mut adjust: std__Ios_Fmtflags = {
        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        operator_bitand_40(_a, 176 as std__Ios_Fmtflags)
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        (*text).len() - 1
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) <= ((*text).len() - 1) {
            'for_body: {
                if (i) == (before) {
                    'loop_: while (padding) > (0_usize) {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                                LvalueRef::bind(&raw mut out),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if (i) < ((*text).len() - 1) {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , ( & ( * text ) ) [   i   ] , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                        LvalueRef::bind(&raw mut out),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub static mut id_25: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub __base: std_locale_facet,
    pub __vptr:
        VPtr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub do_put_11: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_12: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_13: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_14: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_15: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_16: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_17: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_18: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_13(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_15(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_17(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_18(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
        };
    pub unsafe fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn delete_virtual(
        __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub unsafe fn put_2(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    pub unsafe fn put_7(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        if (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        return {
            temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_60,
                    if value {
                        std_numpunct_char_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_60,
                        );
                    } else {
                        std_numpunct_char_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_60,
                        );
                    }
                );
                __cpp2rust_put_126(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_60),
                    0_usize,
                )
            }
        };
    }
    unsafe fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_long_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"L" .as_ptr() , ) ;
    }
    unsafe fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut flags: std__Ios_Fmtflags =
            std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = {
                    let _a: std__Ios_Fmtflags = flags;
                    operator_bitand_40(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_41(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_42(_a)
                    })
                };
                operator_bitor_41(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_41(_a, 512 as std__Ios_Fmtflags)
        });
        out =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this),
                out,
                LvalueRef::bind(stream),
                fill,
                value as u64,
                c"".as_ptr(),
            );
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), flags);
        return out;
    }
    unsafe fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_ptr() as *mut std_ios_base;
        return (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, flag)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    unsafe fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) , c"" .as_ptr() , ) ;
        }
        let mut magnitude: u64 = value as u64;
        if (value) < (0_i64) {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , c"-" .as_ptr() , ) ;
        }
        return {
            let __object = this;
            let _stream: *mut std_ios_base = stream;
            let _sign: *const libc::c_char =
                if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind(stream),
                    2048 as std__Ios_Fmtflags,
                ) {
                    c"+".as_ptr()
                } else {
                    c"".as_ptr()
                };
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(__object),
                out,
                LvalueRef::bind(_stream),
                fill,
                magnitude,
                _sign,
            )
        };
    }
    unsafe fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    unsafe fn __widen(
        __return: *mut Vec<libc::c_char>,
        kinds: LvalueRef<Const<std_ctype_char_>>,
        mut text: *const libc::c_char,
    ) {
        let kinds = kinds.as_ptr() as *const std_ctype_char_;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                {
                    let mut __tmp_61 =
                        { std_ctype_char_::widen_10(LvalueRef::bind(&raw const (*kinds)), *text) };
                    (result).pop();
                    (result).push(__tmp_61);
                    (result).push(0)
                };
            }
            text.prefix_inc();
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
        mut sign: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_30(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut radix: u32 = if (base as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (base as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                10
            }
        } as u32;
        object!(prefix, Vec<libc::c_char>, |prefix| {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen(
                prefix,
                LvalueRef::bind(kinds),
                sign,
            )
        });
        let mut has_base: bool = ((value) != (0_u64))
            && (std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                512 as std__Ios_Fmtflags,
            ));
        if (has_base) && ((radix) == (16_u32)) {
            {
                temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    prefix = std::mem::replace( &mut ( * (temporary!(__tmp_62, std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( &raw mut __tmp_62 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) ) ) )  , vec![0]) ;
                }
            };
        }
        let mut reversed: Vec<libc::c_char> = vec![0];
        let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
        let mut __do_while = true;
        'loop_: while __do_while || ((value) != (0_u64)) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            {
                let mut __tmp_63 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        if (digit) < (10_u32) {
                            (('0' as libc::c_char) as u32).wrapping_add(digit)
                        } else {
                            ((if upper {
                                'A' as libc::c_char
                            } else {
                                'a' as libc::c_char
                            }) as u32)
                                .wrapping_add((digit).wrapping_sub(10_u32))
                        } as libc::c_char,
                    )
                };
                (reversed).pop();
                (reversed).push(__tmp_63);
                (reversed).push(0)
            };
            value = (value).wrapping_div(radix as u64);
        }
        object!(digits, Vec<libc::c_char>, |digits| {
            temporary!(__tmp_64: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_122 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_64 = CxxAllocator::zero_init());
                basic_string_construct_124(digits, _first, _last, LvalueRef::bind(&mut __tmp_64))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        {
            temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_65: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                digits = std::mem::replace(
                    &mut (*(temporary!(__tmp_65, {
                        let _separator: libc::c_char =
                            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                        temporary!(
                            __tmp_66,
                            std_numpunct_char_::grouping(
                                LvalueRef::bind(&raw const (*marks)),
                                &raw mut __tmp_66,
                            )
                        );
                        __cpp2rust_group_121(
                            &raw mut __tmp_65,
                            LvalueRef::bind(&digits),
                            _separator,
                            LvalueRef::bind(&mut __tmp_66),
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                temporary!(__tmp_68: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_67: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut digits;
                        temporary!(
                            __tmp_67,
                            Constructor::construct(
                                &raw mut __tmp_67,
                                ((temporary!(
                                    __tmp_68 = RandomAccessIterator::Vec((digits).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_67),
                            std_ctype_char_::widen_10(
                                LvalueRef::bind(&raw const (*kinds)),
                                '0' as libc::c_char,
                            ),
                        )
                    };
                }
            };
        }
        return {
            temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_69 = {
                        let mut __s = (prefix).clone();
                        __s.append_chars((digits).chars());
                        __s
                    }
                );
                let _prefix: usize = (prefix).len() - 1;
                __cpp2rust_put_126(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_69),
                    _prefix,
                )
            }
        };
    }
    unsafe fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            )
        } else {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            )
        };
        object!(
            text,
            CxxVector<libc::c_char>,
            |text| Constructor::construct(text, ((size as usize).wrapping_add(1_usize),))
        );
        if is_hex {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            );
        } else {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_30(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_70 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_70);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_71 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_71);
                (result).push(0)
            };
            {
                let mut __tmp_72 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_72);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_73 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_73);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_75: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_74: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_74,
                        if is_hex {
                            (&raw mut __tmp_74).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_75,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_75,
                                    )
                                );
                                __cpp2rust_group_121(
                                    &raw mut __tmp_74,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_75),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_76 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_76);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_77 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_77);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_126(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
    unsafe fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            )
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            )
        };
        object!(
            text,
            CxxVector<libc::c_char>,
            |text| Constructor::construct(text, ((size as usize).wrapping_add(1_usize),))
        );
        if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            );
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_30(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_78 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_78);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_79 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_79);
                (result).push(0)
            };
            {
                let mut __tmp_80 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_80);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_81 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_81);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_83: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_82,
                        if is_hex {
                            (&raw mut __tmp_82).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_83,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_83,
                                    )
                                );
                                __cpp2rust_group_121(
                                    &raw mut __tmp_82,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_83),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_84 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_84);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_85 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_85);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_126(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
}
impl Destructible for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut id_29: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    pub __base: std_locale_facet,
    pub __vptr:
        VPtr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub do_get_14: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_15: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_16: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_17: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_18: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_19: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_20: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_21: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_22: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_23: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_24: unsafe fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<*mut ::libc::c_void>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_getIcSt19istreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_getIcSt19istreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            do_get_14: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_14(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_15: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_16: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_16(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_17: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_17(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_18: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_18(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_19: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_19(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_20: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_20(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_21: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_21(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_22: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_22(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_23: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_23(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
            do_get_24: |__this, __a0, __a1, __a2, __a3, __a4| unsafe {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_24(LvalueRef::bind( __this.as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,__a4,)
            },
        };
    pub unsafe fn do_get_14_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_14;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_15_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_15;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_16_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_16;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_17_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_17;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_18_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_18;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_19_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_19;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_20_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_20;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_21_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_21;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_22_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_22;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_23_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_23;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub unsafe fn do_get_24_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<*mut ::libc::c_void>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_get_24;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn delete_virtual(
        __p: *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_ptr()
            as *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub unsafe fn get_10(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_22_virtual ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_14(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut bool;
        if (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            let mut number: i64 = -1_i32 as i64;
            MoveAssignable::move_assign((& mut in_ ).bind_lvalue(), (& mut (std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15_virtual ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( & mut number ) , ) )).bind_rvalue()).as_ptr() ;
            (*value) = (number) != (0_i64);
            if ((number) != (0_i64)) && ((number) != (1_i64)) {
                (*state) = {
                    let _a: std__Ios_Iostate = 4 as std__Ios_Iostate;
                    operator_bitor_48(_a, {
                        let _a: std__Ios_Iostate = *state;
                        operator_bitand_47(_a, 2 as std__Ios_Iostate)
                    })
                };
            }
            return in_;
        }
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(yes, Vec<libc::c_char>, |yes| std_numpunct_char_::truename(
            LvalueRef::bind(&raw const (*marks)),
            yes,
        ));
        object!(no, Vec<libc::c_char>, |no| std_numpunct_char_::falsename(
            LvalueRef::bind(&raw const (*marks)),
            no,
        ));
        let mut may_be_yes: bool = true;
        let mut may_be_no: bool = true;
        let mut at_end: bool = false;
        let mut n: usize = 0_usize;
        'loop_: while ((may_be_yes) && ((n) < ((yes).len() - 1)))
            || ((may_be_no) && ((n) < ((no).len() - 1)))
        {
            if {
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
            } {
                at_end = true;
                break;
            }
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            let mut next_yes: bool =
                (may_be_yes) && ((n) < ((yes).len() - 1)) && ((yes[n] as i32) == (c as i32));
            let mut next_no: bool =
                (may_be_no) && ((n) < ((no).len() - 1)) && ((no[n] as i32) == (c as i32));
            if (!(next_yes)) && (!(next_no)) {
                break;
            }
            may_be_yes = next_yes;
            may_be_no = next_no;
            n.prefix_inc();
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        let mut is_yes: bool = (may_be_yes) && ((n) == ((yes).len() - 1)) && ((n) != (0_usize));
        let mut is_no: bool = (may_be_no) && ((n) == ((no).len() - 1)) && ((n) != (0_usize));
        (*value) = (is_yes) && (!(is_no));
        (*state) = if (is_yes as i32) != (is_no as i32) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_74)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut failbit_73)
        };
        if at_end {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn do_get_15(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut i64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_16(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut i64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long_long ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_17(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u16;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_short ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_18(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u32;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_int ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_19(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_20(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long_long ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_21(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f32;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_float ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_22(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_double ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_23(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f64;
        return std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_long_double ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( value ) , ) ;
    }
    unsafe fn do_get_24(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<*mut ::libc::c_void>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut *mut ::libc::c_void;
        let mut flags: std__Ios_Fmtflags =
            std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_40(_a, {
                    let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                    operator_bitnot_42(_a)
                })
            };
            operator_bitor_41(_a, 8 as std__Ios_Fmtflags)
        });
        let mut address: u64 = 0_u64;
        MoveAssignable::move_assign((& mut in_ ).bind_lvalue(), (& mut (std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this ) , in_ , end , LvalueRef ::bind ( stream ) , LvalueRef ::bind ( state ) , LvalueRef ::bind ( & mut address ) , ) )).bind_rvalue()).as_ptr() ;
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), flags);
        (*value) = address as *mut ::libc::c_void;
        return in_;
    }
    unsafe fn __digit(mut c: libc::c_char) -> i32 {
        if ((c as i32) >= ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((c as i32) <= ((('9' as libc::c_char) as libc::c_char) as i32))
        {
            return (c as i32) - ((('0' as libc::c_char) as libc::c_char) as i32);
        }
        if ((c as i32) >= ((('a' as libc::c_char) as libc::c_char) as i32))
            && ((c as i32) <= ((('f' as libc::c_char) as libc::c_char) as i32))
        {
            return ((c as i32) - ((('a' as libc::c_char) as libc::c_char) as i32)) + (10);
        }
        if ((c as i32) >= ((('A' as libc::c_char) as libc::c_char) as i32))
            && ((c as i32) <= ((('F' as libc::c_char) as libc::c_char) as i32))
        {
            return ((c as i32) - ((('A' as libc::c_char) as libc::c_char) as i32)) + (10);
        }
        return 99;
    }
    unsafe fn __parse_27(
        mut text: *const libc::c_char,
        mut end: *mut *mut libc::c_char,
        value: LvalueRef<f32>,
    ) {
        let value = value.as_ptr() as *mut f32;
        (*value) = libc::strtof(text, end);
    }
    unsafe fn __parse_28(
        mut text: *const libc::c_char,
        mut end: *mut *mut libc::c_char,
        value: LvalueRef<f64>,
    ) {
        let value = value.as_ptr() as *mut f64;
        (*value) = libc::strtod(text, end);
    }
    unsafe fn __parse_29(
        mut text: *const libc::c_char,
        mut end: *mut *mut libc::c_char,
        value: LvalueRef<f64>,
    ) {
        let value = value.as_ptr() as *mut f64;
        (*value) = libc::strtod(text, end);
    }
    unsafe fn __get_integer_26_long(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut i64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = true;
        let max: u64 = (<i64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_i64;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as i64;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_integer_26_long_long(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut i64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = true;
        let max: u64 = (<i64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_i64;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as i64;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_integer_26_unsigned_short(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u16;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = false;
        let max: u64 = (<u16>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_u16;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <u16>::MIN
            } else {
                <u16>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u16;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_integer_26_unsigned_int(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u32;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = false;
        let max: u64 = (<u32>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_u32;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <u32>::MIN
            } else {
                <u32>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u32;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_integer_26_unsigned_long(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = false;
        let max: u64 = (<u64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_u64;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            };
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_integer_26_unsigned_long_long(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut u64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut basefield: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_40(_a, 74 as std__Ios_Fmtflags)
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let mut is_mark: FnPtr<fn(libc::c_char) -> bool> = lambda!(
            {
                let has_groups: *mut bool = &mut has_groups;
                let separator: *mut libc::c_char = &mut separator;
                let point: *mut libc::c_char = &mut point;
            },
            |mut c: libc::c_char| -> bool {
                return ((*has_groups) && ((c as i32) == ((*separator) as i32)))
                    || ((c as i32) == ((*point) as i32));
            }
        );
        let mut negative: bool = false;
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            let mut c: libc::c_char =
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                );
            if (((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32))
                || ((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32)))
                && (!(is_mark.call(c)))
            {
                negative = (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        }) && ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
            LvalueRef::bind(&raw const in_),
        ) as i32)
            == ((('0' as libc::c_char) as libc::c_char) as i32))
            && ((base) != (10))
            && (!(is_mark.call(
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ),
            )))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
            if ({
                let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
                operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
            }) && ((base) != (8))
                && (!(is_mark.call(
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ),
                )))
                && (((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const in_),
                ) as i32)
                    == ((('x' as libc::c_char) as libc::c_char) as i32))
                    || ((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    ) as i32)
                        == ((('X' as libc::c_char) as libc::c_char) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut in_),
                );
            } else if (base) == (0) {
                base = 8;
            } else if (base) == (16) {
                group = 1;
            }
        }
        if (base) == (0) {
            base = 10;
        }
        let is_signed: bool = false;
        let max: u64 = <u64>::MAX;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == (point as i32) {
                    break 'loop_;
                }
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (digit) >= (base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number) > (((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64)) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if !((groups).empty()) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
            if !(__cpp2rust_check_groups_125(LvalueRef::bind(&groups), LvalueRef::bind(&grouping)))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        }
        if (!(any)) || (!(valid)) {
            (*value) = 0_u64;
            (*state) = 4 as std__Ios_Iostate;
        } else if overflow {
            (*value) = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            (*state) = 4 as std__Ios_Iostate;
        } else {
            (*value) = if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u64;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_float_30_float(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f32;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((groups).empty()) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['.' as libc::c_char]);
                    };
                    has_point = true;
                } else if (digit) < (10) {
                    {
                        (text).append_chars(&[
                            ((('0' as libc::c_char) as i32) + (digit)) as libc::c_char
                        ]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((digit) == (14)) && (has_digits) && (!(has_exponent)) {
                    if (!((groups).empty())) && (!(has_point)) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['e' as libc::c_char]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32))
                    || ((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32)))
                    && (((text).len() <= 1)
                        || (((*{
                            let __n = (text).len() - 2;
                            &mut (text)[__n]
                        }) as i32)
                            == (('e' as libc::c_char) as i32)))
                {
                    {
                        (text).append_chars(&[
                            if (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32) {
                                '-' as libc::c_char
                            } else {
                                '+' as libc::c_char
                            },
                        ]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if (!((groups).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
        }
        (*value) = 0_f32;
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_86: Vec<libc::c_char> = ZeroInitialization::zero_init());
                std___cpp2rust_c_locale::constructor_1(
                    guard,
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_86 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            });
            let mut rest: *mut libc::c_char = std::ptr::null_mut();
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_27(
                (text).as_ptr(),
                &mut rest as *mut *mut libc::c_char,
                LvalueRef::bind(value),
            );
            if ((*rest) as i32) != (('\0' as libc::c_char) as i32) {
                (*value) = 0_f32;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) > (<f32>::MAX) {
                (*value) = <f32>::MAX;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) < (-3.4028235e+38_f32 as f32) {
                (*value) = -3.4028235e+38_f32 as f32;
                (*state) = 4 as std__Ios_Iostate;
            }
            if (!((groups).empty()))
                && (!(__cpp2rust_check_groups_125(
                    LvalueRef::bind(&groups),
                    LvalueRef::bind(&grouping),
                )))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        } else {
            (*state) = 4 as std__Ios_Iostate;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_float_30_double(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((groups).empty()) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['.' as libc::c_char]);
                    };
                    has_point = true;
                } else if (digit) < (10) {
                    {
                        (text).append_chars(&[
                            ((('0' as libc::c_char) as i32) + (digit)) as libc::c_char
                        ]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((digit) == (14)) && (has_digits) && (!(has_exponent)) {
                    if (!((groups).empty())) && (!(has_point)) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['e' as libc::c_char]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32))
                    || ((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32)))
                    && (((text).len() <= 1)
                        || (((*{
                            let __n = (text).len() - 2;
                            &mut (text)[__n]
                        }) as i32)
                            == (('e' as libc::c_char) as i32)))
                {
                    {
                        (text).append_chars(&[
                            if (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32) {
                                '-' as libc::c_char
                            } else {
                                '+' as libc::c_char
                            },
                        ]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if (!((groups).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
        }
        (*value) = 0_f64;
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
                std___cpp2rust_c_locale::constructor_1(
                    guard,
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_87 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            });
            let mut rest: *mut libc::c_char = std::ptr::null_mut();
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_28(
                (text).as_ptr(),
                &mut rest as *mut *mut libc::c_char,
                LvalueRef::bind(value),
            );
            if ((*rest) as i32) != (('\0' as libc::c_char) as i32) {
                (*value) = 0_f64;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) > (<f64>::MAX) {
                (*value) = <f64>::MAX;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) < (-1.7976931348623157e+308_f64 as f64) {
                (*value) = -1.7976931348623157e+308_f64 as f64;
                (*state) = 4 as std__Ios_Iostate;
            }
            if (!((groups).empty()))
                && (!(__cpp2rust_check_groups_125(
                    LvalueRef::bind(&groups),
                    LvalueRef::bind(&grouping),
                )))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        } else {
            (*state) = 4 as std__Ios_Iostate;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
    unsafe fn __get_float_30_long_double(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let state = state.as_ptr() as *mut std__Ios_Iostate;
        let value = value.as_ptr() as *mut f64;
        let marks: *const std_numpunct_char_ = (use_facet_32(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        object!(grouping, Vec<libc::c_char>, |grouping| {
            std_numpunct_char_::grouping(LvalueRef::bind(&raw const (*marks)), grouping)
        });
        let mut has_groups: bool = __cpp2rust_has_groups_120(LvalueRef::bind(&grouping));
        let mut separator: libc::c_char =
            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
        let mut point: libc::c_char =
            std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks)));
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        object!(groups, CxxVector<i32>, |groups| Constructor::construct(
            groups,
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_ne_100(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            'for_body: {
                let mut c: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const in_),
                    );
                let mut digit : i32 = std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit ( c , ) ;
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if (group) == (0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((groups).empty()) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['.' as libc::c_char]);
                    };
                    has_point = true;
                } else if (digit) < (10) {
                    {
                        (text).append_chars(&[
                            ((('0' as libc::c_char) as i32) + (digit)) as libc::c_char
                        ]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((digit) == (14)) && (has_digits) && (!(has_exponent)) {
                    if (!((groups).empty())) && (!(has_point)) {
                        CxxVector::push_back((&mut groups).bind_lvalue(), group);
                    }
                    {
                        (text).append_chars(&['e' as libc::c_char]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as libc::c_char) as libc::c_char) as i32))
                    || ((c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32)))
                    && (((text).len() <= 1)
                        || (((*{
                            let __n = (text).len() - 2;
                            &mut (text)[__n]
                        }) as i32)
                            == (('e' as libc::c_char) as i32)))
                {
                    {
                        (text).append_chars(&[
                            if (c as i32) == ((('-' as libc::c_char) as libc::c_char) as i32) {
                                '-' as libc::c_char
                            } else {
                                '+' as libc::c_char
                            },
                        ]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                &raw mut in_,
            ));
        }
        if (!((groups).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((&mut groups).bind_lvalue(), group);
        }
        (*value) = 0_f64;
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_88: Vec<libc::c_char> = ZeroInitialization::zero_init());
                std___cpp2rust_c_locale::constructor_1(
                    guard,
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_88 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
                )
            });
            let mut rest: *mut libc::c_char = std::ptr::null_mut();
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_29(
                (text).as_ptr(),
                &mut rest as *mut *mut libc::c_char,
                LvalueRef::bind(value),
            );
            if ((*rest) as i32) != (('\0' as libc::c_char) as i32) {
                (*value) = 0_f64;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) > (<f64>::MAX) {
                (*value) = <f64>::MAX;
                (*state) = 4 as std__Ios_Iostate;
            } else if (*value) < (f64::NEG_INFINITY as f64) {
                (*value) = f64::NEG_INFINITY as f64;
                (*state) = 4 as std__Ios_Iostate;
            }
            if (!((groups).empty()))
                && (!(__cpp2rust_check_groups_125(
                    LvalueRef::bind(&groups),
                    LvalueRef::bind(&grouping),
                )))
            {
                (*state) = 4 as std__Ios_Iostate;
            }
        } else {
            (*state) = 4 as std__Ios_Iostate;
        }
        if {
            let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &in_;
            operator_eq_98(LvalueRef::bind(_a), LvalueRef::bind(&end))
        } {
            {
                let _a: *mut std__Ios_Iostate = state;
                operator_bitor_assign_50(LvalueRef::bind(_a), 2 as std__Ios_Iostate)
            };
        }
        return in_;
    }
}
impl Destructible for std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut table_115: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
            std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    pub __base: std_ios_base,
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    tie_: *mut std_basic_ostream_char__std_char_traits_char__,
    fill_: libc::c_char,
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ios_char__std_char_traits_char__) {
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return !(std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this)));
    }
    pub unsafe fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this));
    }
    pub unsafe fn rdstate(this: LvalueRef<Const<Self>>) -> std__Ios_Iostate {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).__base.state_;
    }
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_48(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_47(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_89: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_89 = make_error_code_35(std_io_errc_stream,)
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    pub unsafe fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let __object = this;
            let _state: std__Ios_Iostate = {
                let _a: std__Ios_Iostate = (*this).__base.state_;
                operator_bitor_48(_a, state)
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn fail(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_47(_a, {
                let _a: std__Ios_Iostate = 1 as std__Ios_Iostate;
                operator_bitor_48(_a, 4 as std__Ios_Iostate)
            })
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_47(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).tie_;
    }
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_char__std_char_traits_char__,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let mut old: *mut std_basic_ostream_char__std_char_traits_char__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    pub unsafe fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).buffer_;
    }
    pub unsafe fn fill_19(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return if (*this).has_fill_ {
            (*this).fill_
        } else {
            std_basic_ios_char__std_char_traits_char__::widen(
                LvalueRef::bind(this),
                ' ' as libc::c_char,
            )
        };
    }
    pub unsafe fn widen(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_ctype_char_::widen_10(
            LvalueRef::bind(
                &raw const (*((use_facet_30(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_50(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_47(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub unsafe fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_50(LvalueRef::bind(_a), state)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).tie_).write(std::ptr::null_mut());
        (&raw mut (*this).fill_).write(0 as libc::c_char);
        (&raw mut (*this).has_fill_).write(false);
    }
    unsafe fn init(
        this: LvalueRef<Self>,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.flags_ = {
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_41(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_74)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_71)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        std_ios_base::__swap_format(
            LvalueRef::bind(&raw mut (*this).__base),
            LvalueRef::bind(&mut (*other).__base),
        );
        swap(
            (&mut (*this).tie_).bind_lvalue(),
            (&mut (*other).tie_).bind_lvalue(),
        );
        swap(
            (&mut (*this).fill_).bind_lvalue(),
            (&mut (*other).fill_).bind_lvalue(),
        );
        swap(
            (&mut (*this).has_fill_).bind_lvalue(),
            (&mut (*other).has_fill_).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub __base: std_ios_base,
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    tie_: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    fill_: i32,
    has_fill_: bool,
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
            c"St9basic_iosIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    ) -> *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let mut old: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).tie_).write(std::ptr::null_mut());
        (&raw mut (*this).fill_).write(0_i32);
        (&raw mut (*this).has_fill_).write(false);
    }
    unsafe fn init(
        this: LvalueRef<Self>,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        (*this).__base.flags_ = {
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_41(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_74)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_71)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        std_ios_base::__swap_format(
            LvalueRef::bind(&raw mut (*this).__base),
            LvalueRef::bind(&mut (*other).__base),
        );
        swap(
            (&mut (*this).tie_).bind_lvalue(),
            (&mut (*other).tie_).bind_lvalue(),
        );
        swap(
            (&mut (*this).fill_).bind_lvalue(),
            (&mut (*other).fill_).bind_lvalue(),
        );
        swap(
            (&mut (*this).has_fill_).bind_lvalue(),
            (&mut (*other).has_fill_).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__sentry {
    stream_: *mut std_basic_ostream_char__std_char_traits_char__,
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).ok_).write(false);
        if (!((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )))
        .is_null()))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*stream).__vbase_ptr),
            )))
        {
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                ))),
            ));
        }
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            (*this).ok_ = true;
        } else if std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                4 as std__Ios_Iostate,
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_char__sentry;
        return (*this).ok_;
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__sentry;
        if ((({
            let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr).__base,
            ));
            operator_bitand_40(_a, 8192 as std__Ios_Fmtflags)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            && (!((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            .is_null()))
            && ((std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*(*this).stream_).__vbase_ptr),
                ))),
            ))) == (-1_i32))
        {
            std_basic_ios_char__std_char_traits_char__::__set_state(
                LvalueRef::bind(&raw mut (*(*(*this).stream_).__vbase_ptr)),
                1 as std__Ios_Iostate,
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shl_6(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37__Bool(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_15(
        this: LvalueRef<Self>,
        mut value: f32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_double(
                LvalueRef::bind(this),
                value as f64,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_16(
        this: LvalueRef<Self>,
        mut value: f64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_double(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        if !((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
            &raw const (*(*this).__vbase_ptr),
        )))
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
            );
            if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    if (std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ))) == (-1_i32)
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            &raw mut (*(*this).__vbase_ptr),
                        ));
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                        state,
                    );
                }
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __put_text(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                let mut padding: isize = if (std_ios_base::width_11(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr).__base,
                ))) > (n)
                {
                    (std_ios_base::width_11(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ))) - (n)
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ));
                    operator_bitand_40(_a, 176 as std__Ios_Fmtflags)
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || (std_basic_ostream_char__std_char_traits_char__::__pad(
                        LvalueRef::bind(this),
                        padding,
                    )))
                    && ((std_basic_streambuf_char__std_char_traits_char__::sputn(
                        LvalueRef::bind(
                            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                            )),
                        ),
                        chars,
                        n,
                    )) == (n))
                    && ((!(left))
                        || (std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this),
                            padding,
                        )));
                std_ios_base::width_12(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr).__base),
                    0_isize,
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if !(good) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    1 as std__Ios_Iostate,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
    }
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_90: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_90 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_91 = char_traits_eof_87() as i32);
                        char_traits_eq_int_type_88(
                            LvalueRef::bind(&mut __tmp_90),
                            LvalueRef::bind(&mut __tmp_91),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
    unsafe fn __insert_37_double(
        this: LvalueRef<Self>,
        mut value: f64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_92: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_92 = {
                                let __object = &raw const ( * ((use_facet_31 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_7 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __insert_37__Bool(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_93: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_93 = {
                                let __object = &raw const ( * ((use_facet_31 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ostream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_ostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
    }
}
impl Destructible for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ostream_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_shl_128(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut c: libc::c_char,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    return LvalueRef::bind(
        (std_basic_ostream_char__std_char_traits_char__::__put_text(
            LvalueRef::bind(&raw mut (*out)),
            (&raw mut c as *mut libc::c_char).cast_const(),
            1_isize,
        ))
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_129(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind(
        ({
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: isize = ((*text).len() - 1) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(&raw mut (*out)),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_istream_char__sentry {
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        (&raw mut (*this).ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                if !((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                )))
                .is_null())
                {
                    std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(
                            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
                        )),
                    ));
                }
                if (!(keep_spaces))
                    && ((({
                        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                            &raw const (*(*stream).__vbase_ptr).__base,
                        ));
                        operator_bitand_40(_a, 4096 as std__Ios_Fmtflags)
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                        LvalueRef::bind(&raw mut (*stream)),
                    );
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*stream).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
        }
        if (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        ))) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            (*this).ok_ = true;
        } else {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                {
                    let _a: std__Ios_Iostate = state;
                    operator_bitor_48(_a, 4 as std__Ios_Iostate)
                },
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_istream_char__sentry;
        return (*this).ok_;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_istream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shr_16(
        this: LvalueRef<Self>,
        value: LvalueRef<f64>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let value = value.as_ptr() as *mut f64;
        return LvalueRef::bind(
            (std_basic_istream_char__std_char_traits_char__::__extract_50_double(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            ))
            .as_ptr() as *mut std_basic_istream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn putback(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        (*this).count_ = 0_isize;
        {
            let __object = &raw mut (*(*this).__vbase_ptr);
            let _state: std__Ios_Iostate = {
                let _a: std__Ios_Iostate = std_basic_ios_char__std_char_traits_char__::rdstate(
                    LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                );
                operator_bitand_47(_a, {
                    let _a: std__Ios_Iostate = 2 as std__Ios_Iostate;
                    operator_bitnot_49(_a)
                })
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)), true)
        );
        if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                good = (!((std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                    LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                ))
                .is_null()))
                    && (!(std_basic_istream_char__std_char_traits_char__::__is_end(
                        std_basic_streambuf_char__std_char_traits_char__::sputbackc(
                            LvalueRef::bind(
                                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                )),
                            ),
                            c,
                        ),
                    )));
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if !(good) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    1 as std__Ios_Iostate,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __is_end(mut c: i32) -> bool {
        return {
            temporary!(__tmp_94: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_94 = char_traits_eof_87() as i32);
                char_traits_eq_int_type_88(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_94))
            }
        };
    }
    pub unsafe fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let kinds: *const std_ctype_char_ = (use_facet_30(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base)))
                .as_ptr() as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*this).__vbase_ptr),
            ))),
        ));
        'loop_: while (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
            && (std_ctype_char_::is_2(
                LvalueRef::bind(&raw const (*kinds)),
                8192 as u16,
                char_traits_to_char_type_92(LvalueRef::bind(&c)) as libc::c_char,
            ))
        {
            c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr),
                ))),
            ));
        }
        return if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut eofbit_72)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_74)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
        swap(
            ((&mut (*this).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
    }
    unsafe fn __extract_50_double(
        this: LvalueRef<Self>,
        value: LvalueRef<f64>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let value = value.as_ptr() as *mut f64;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)), false)
        );
        if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    in_,
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                let mut end: std_istreambuf_iterator_char__std_char_traits_char__ =
                    <std_istreambuf_iterator_char__std_char_traits_char__>::default();
                {
                    let __object = &raw const ( * ((use_facet_33 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ ) ) ;
                    let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::get_10(
                        LvalueRef::bind(__object),
                        in_,
                        end,
                        LvalueRef::bind(_stream),
                        LvalueRef::bind(&mut state),
                        LvalueRef::bind(value),
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (*this).count_ = 0_isize;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_istream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    count_: isize,
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_istreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
        swap(
            ((&mut (*this).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (*this).count_ = 0_isize;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        std_basic_istream_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_shr_130(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    c: LvalueRef<libc::c_char>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    let c = c.as_ptr() as *mut libc::c_char;
    object!(
        ok,
        std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(in_), false)
    );
    if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        match ::libcc2rs::catch::<()>(&["..."], || unsafe {
            let mut read: i32 =
                std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                    &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                        LvalueRef::bind(&raw const (*(*in_).__vbase_ptr)),
                    )),
                ));
            if {
                temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_95 = char_traits_eof_87() as i32);
                    char_traits_eq_int_type_88(
                        LvalueRef::bind(&read),
                        LvalueRef::bind(&mut __tmp_95),
                    )
                }
            } {
                state = {
                    let _a: std__Ios_Iostate = 2 as std__Ios_Iostate;
                    operator_bitor_48(_a, 4 as std__Ios_Iostate)
                };
            } else {
                (*c) = char_traits_to_char_type_92(LvalueRef::bind(&read)) as libc::c_char;
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                    &raw mut (*(*in_).__vbase_ptr),
                ));
            }
            _ => unreachable!(),
        };
        if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*in_).__vbase_ptr)),
                state,
            );
        }
    }
    return LvalueRef::bind(in_);
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_istream_char__std_char_traits_char__,
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_iostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_iostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    pub __base: std_basic_istream_wchar_t__std_char_traits_wchar_t__,
    pub __base_1: std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>(
            c"St14basic_iostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    mode_: std__Ios_Openmode,
    buffer_: *mut libc::c_char,
    size_: usize,
    data_: CxxVector<libc::c_char>,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
            >(c"NSt7__cxx1115basic_stringbufIcSt11char_traitsIcESaIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::setbuf(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekpos(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::showmanyc(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::underflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::pbackfail(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::overflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
            },
        };
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_2(this: *mut Self, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        basic_string_get_allocator_131(&raw mut (*this).allocator_, LvalueRef::bind(text));
        {
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: usize = (*text).len() - 1;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn str_8(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        __return.write(
            std::slice::from_raw_parts(
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_24(
                    LvalueRef::bind(this),
                ),
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                    LvalueRef::bind(this),
                ),
            )
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
        );
        return;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return char_traits_eof_87() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_87() as i32;
        }
        return char_traits_to_int_type_89(LvalueRef::bind(
            &(*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))),
        )) as i32;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return -1_i32 as isize;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        return ((std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        )) as usize)
            .wrapping_sub(
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_87() as i32;
        }
        if {
            temporary!(__tmp_96: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_96 = char_traits_eof_87() as i32);
                char_traits_eq_int_type_88(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_96))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_132(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_97: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_97 = char_traits_to_char_type_92(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_90(
                    LvalueRef::bind(&mut __tmp_97),
                    LvalueRef::bind(
                        &(*std_basic_streambuf_char__std_char_traits_char__::gptr(
                            LvalueRef::bind(&raw const (*this).__base),
                        )
                        .offset((-1_i32) as isize)),
                    ),
                )
            }
        };
        if (!(same))
            && (!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind((this).cast_const()),
                16 as std__Ios_Openmode,
            )))
        {
            return char_traits_eof_87() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_92(LvalueRef::bind(&c)) as libc::c_char;
        }
        return c;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        )) {
            return char_traits_eof_87() as i32;
        }
        if {
            temporary!(__tmp_98: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_98 = char_traits_eof_87() as i32);
                char_traits_eq_int_type_88(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_98))
            }
        } {
            return char_traits_not_eof_132(LvalueRef::bind(&c)) as i32;
        }
        let mut grows: bool = (std_basic_streambuf_char__std_char_traits_char__::pptr(
            LvalueRef::bind(&raw const (*this).__base),
        )) == (std_basic_streambuf_char__std_char_traits_char__::epptr(
            LvalueRef::bind(&raw const (*this).__base),
        ));
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut written: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            if !(((*this).buffer_).is_null()) {
                {
                    temporary!(__tmp_99: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_99 = (*this).buffer_)).bind_parameter_object(),
                        (&mut ((*this).buffer_.offset(((*this).size_) as isize)))
                            .bind_parameter_object(),
                    )
                };
                (*this).buffer_ = std::ptr::null_mut();
            }
            CxxVector::resize(
                (&mut (*this).data_).bind_lvalue(),
                if (((*this).data_).size()) < (256_usize) {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this).data_).size())
                },
            );
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                read,
                written,
            );
        }
        (*std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_92(LvalueRef::bind(&c)) as libc::c_char;
        std_basic_streambuf_char__std_char_traits_char__::pbump(
            LvalueRef::bind(&raw mut (*this).__base),
            1,
        );
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
        }
        return c;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut chars: *mut libc::c_char,
        mut n: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (!((chars).is_null())) && ((n) >= (0_isize)) {
            (*this).buffer_ = chars;
            (*this).size_ = n as usize;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                0_usize,
                0_usize,
            );
        }
        return &mut (*this).__base as *mut std_basic_streambuf_char__std_char_traits_char__;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut reads: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                8 as std__Ios_Openmode,
            );
        let mut writes: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                16 as std__Ios_Openmode,
            );
        if (   ( ! ( reads ) ) && ( ! ( writes ) )   ) || (   ( reads ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  8 as std__Ios_Openmode   , ) ) )   ) || (   ( writes ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  16 as std__Ios_Openmode   , ) ) )   ) || (   ( reads ) && ( writes ) && (   (   from as i32   ) == (   (1 as std__Ios_Seekdir ) as i32   )   )   ) { return { let mut __v: std_fpos___mbstate_t_  = ZeroInitialization::zero_init(); std_fpos___mbstate_t_::constructor_2(&raw mut __v,   - 1_i32 as i64   ) ;
__v } ;
}
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = (*this).size_ as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                ((std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::eback(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            } else {
                ((std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::pbase(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            };
        }
        let mut target: i64 = (base) + (offset);
        if ((target) < (0_i64)) || ((target) > ((*this).size_ as i64)) {
            return {
                let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                __v
            };
        }
        let mut read: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        {
            let _read: usize = if reads { target as usize } else { read };
            let _written: usize = if writes { target as usize } else { written };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                _read,
                _written,
            )
        };
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, target);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual ( LvalueRef::bind(this ) , std_fpos___mbstate_t_::to_i64 ( LvalueRef::bind(&raw const position ) , ) ,  0 as std__Ios_Seekdir   , which , ) ;
    }
    unsafe fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({
            let _a: std__Ios_Openmode = mode;
            operator_bitand_45(_a, bit)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
            (*this).mode_,
            bit,
        );
    }
    unsafe fn __offset(mut begin: *const libc::c_char, mut next: *const libc::c_char) -> usize {
        return (((next as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize;
    }
    unsafe fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        return if (written) > ((*this).size_) {
            written
        } else {
            (*this).size_
        };
    }
    unsafe fn __update(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut end: usize =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind((this).cast_const()),
            );
        if (end) != ((*this).size_) {
            (*this).size_ = end;
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut data: *mut libc::c_char =
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                    LvalueRef::bind(this),
                );
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
    }
    unsafe fn __data_23(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            (*this).buffer_
        } else {
            ((*this).data_).data()
        };
    }
    unsafe fn __data_24(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            ((*this).buffer_).cast_const()
        } else {
            ((*this).data_).data().cast_const()
        };
    }
    unsafe fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut data: *mut libc::c_char =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                LvalueRef::bind(this),
            );
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _end: *mut libc::c_char = data.offset(
                    (if !(((*this).buffer_).is_null()) {
                        (*this).size_
                    } else {
                        ((*this).data_).size()
                    }) as isize,
                );
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _end,
                )
            };
            'loop_: while (written) > (0_usize) {
                let mut count: i32 = if (written) > (((1) << (30)) as usize) {
                    (1) << (30)
                } else {
                    written as i32
                };
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(&raw mut (*this).__base),
                    count,
                );
                written = (written).wrapping_sub(count as usize);
            }
        }
    }
    unsafe fn __set(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        object!(
            data,
            CxxVector<libc::c_char>,
            |data| Constructor::construct(data, (if (n) < (1_usize) { 1_usize } else { n },))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(data).element(i)) = *chars.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (&mut (*this).data_).bind_lvalue(),
            (&mut data).bind_lvalue(),
        );
        (*this).buffer_ = std::ptr::null_mut();
        (*this).size_ = n;
        {
            let __object = this;
            let _written: usize =
                if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                    (*this).mode_,
                    {
                        let _a: std__Ios_Openmode = 2 as std__Ios_Openmode;
                        operator_bitor_46(_a, 1 as std__Ios_Openmode)
                    },
                ) {
                    n
                } else {
                    0_usize
                };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(__object),
                0_usize,
                _written,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_istream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_istringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_3(
            &raw mut (*this).buffer_,
            LvalueRef::bind(text),
            {
                let _a: std__Ios_Openmode = mode;
                operator_bitor_46(_a, 8 as std__Ios_Openmode)
            },
        );
        {
            let _buffer: *mut std_basic_streambuf_char__std_char_traits_char__ =
                &mut (*this).buffer_.__base
                    as *mut std_basic_streambuf_char__std_char_traits_char__;
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                _buffer,
            )
        };
    }
}
impl Destructible for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_ostringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            &raw mut (*this).buffer_,
            16 as std__Ios_Openmode,
        );
        {
            let _buffer: *mut std_basic_streambuf_char__std_char_traits_char__ =
                &mut (*this).buffer_.__base
                    as *mut std_basic_streambuf_char__std_char_traits_char__;
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                _buffer,
            )
        };
    }
    pub unsafe fn str_12(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
            LvalueRef::bind(&raw const (*this).buffer_),
            __return,
        );
        return;
    }
}
impl Destructible for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_multiply_133(
    re: LvalueRef<f32>,
    im: LvalueRef<f32>,
    mut c: f32,
    mut d: f32,
) {
    let re = re.as_ptr() as *mut f32;
    let im = im.as_ptr() as *mut f32;
    let result: ::libcc2rs::Complex<f32> =
        (::libcc2rs::Complex::new(*re, *im)) * (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
pub unsafe fn __cpp2rust_divide_134(
    re: LvalueRef<f32>,
    im: LvalueRef<f32>,
    mut c: f32,
    mut d: f32,
) {
    let re = re.as_ptr() as *mut f32;
    let im = im.as_ptr() as *mut f32;
    let result: ::libcc2rs::Complex<f32> =
        (::libcc2rs::Complex::new(*re, *im)) / (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
pub unsafe fn __cpp2rust_multiply_135(
    re: LvalueRef<f64>,
    im: LvalueRef<f64>,
    mut c: f64,
    mut d: f64,
) {
    let re = re.as_ptr() as *mut f64;
    let im = im.as_ptr() as *mut f64;
    let result: ::libcc2rs::Complex<f64> =
        (::libcc2rs::Complex::new(*re, *im)) * (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
pub unsafe fn __cpp2rust_divide_136(
    re: LvalueRef<f64>,
    im: LvalueRef<f64>,
    mut c: f64,
    mut d: f64,
) {
    let re = re.as_ptr() as *mut f64;
    let im = im.as_ptr() as *mut f64;
    let result: ::libcc2rs::Complex<f64> =
        (::libcc2rs::Complex::new(*re, *im)) / (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_complex_float_ {
    re_: f32,
    im_: f32,
}
impl std_complex_float_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        re: LvalueRef<Const<f32>>,
        im: LvalueRef<Const<f32>>,
    ) {
        let re = re.as_ptr() as *const f32;
        let im = im.as_ptr() as *const f32;
        (&raw mut (*this).re_).write(*re);
        (&raw mut (*this).im_).write(*im);
    }
    pub unsafe fn real_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).re_;
    }
    pub unsafe fn imag_5(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).im_;
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f32>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut std_complex_float_;
        let value = value.as_ptr() as *const f32;
        (*this).re_ /= *value;
        (*this).im_ /= *value;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign_16_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut std_complex_float_;
        let other = other.as_ptr() as *const std_complex_float_;
        {
            let _re: *mut f32 = &mut (*this).re_;
            let _im: *mut f32 = &mut (*this).im_;
            let _c: f32 = std_complex_float_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f32 = std_complex_float_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_multiply_133(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_div_assign_17_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut std_complex_float_;
        let other = other.as_ptr() as *const std_complex_float_;
        {
            let _re: *mut f32 = &mut (*this).re_;
            let _im: *mut f32 = &mut (*this).im_;
            let _c: f32 = std_complex_float_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f32 = std_complex_float_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_divide_134(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_complex_double_ {
    re_: f64,
    im_: f64,
}
impl std_complex_double_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        re: LvalueRef<Const<f64>>,
        im: LvalueRef<Const<f64>>,
    ) {
        let re = re.as_ptr() as *const f64;
        let im = im.as_ptr() as *const f64;
        (&raw mut (*this).re_).write(*re);
        (&raw mut (*this).im_).write(*im);
    }
    pub unsafe fn real_4(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_complex_double_;
        return (*this).re_;
    }
    pub unsafe fn imag_5(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_complex_double_;
        return (*this).im_;
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let value = value.as_ptr() as *const f64;
        (*this).re_ /= *value;
        (*this).im_ /= *value;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign_16_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        {
            let _re: *mut f64 = &mut (*this).re_;
            let _im: *mut f64 = &mut (*this).im_;
            let _c: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_multiply_135(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_div_assign_17_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        {
            let _re: *mut f64 = &mut (*this).re_;
            let _im: *mut f64 = &mut (*this).im_;
            let _c: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_divide_136(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_mul_137(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_mul_assign_16_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_div_138(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_div_assign_17_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_div_139(
    a: LvalueRef<Const<std_complex_float_>>,
    b: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let a = a.as_ptr() as *const std_complex_float_;
    let b = b.as_ptr() as *const std_complex_float_;
    let mut result: std_complex_float_ = *a;
    std_complex_float_::operator_div_assign_17_float(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_div_140(
    a: LvalueRef<Const<std_complex_float_>>,
    b: LvalueRef<Const<f32>>,
) -> std_complex_float_ {
    let a = a.as_ptr() as *const std_complex_float_;
    let b = b.as_ptr() as *const f32;
    let mut result: std_complex_float_ = *a;
    std_complex_float_::operator_div_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_div_141(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const f64;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_div_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_shr_142(
    is: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    value: LvalueRef<std_complex_double_>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let is = is.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    let value = value.as_ptr() as *mut std_complex_double_;
    let mut c: libc::c_char = 0 as libc::c_char;
    if std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
        &raw const (*(*(({
            let _in_: *mut std_basic_istream_char__std_char_traits_char__ = is;
            operator_shr_130(LvalueRef::bind(_in_), LvalueRef::bind(&mut c))
        })
        .as_ptr() as *mut std_basic_istream_char__std_char_traits_char__))
            .__vbase_ptr),
    )) {
        return LvalueRef::bind(is);
    }
    let mut re: f64 = 0_f64;
    if {
        temporary!(__tmp_100: libc::c_char = ZeroInitialization::zero_init());
        !({
            temporary!(
                __tmp_100 = std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
                    '(' as libc::c_char,
                )
            );
            char_traits_eq_90(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_100))
        })
    } {
        std_basic_istream_char__std_char_traits_char__::putback(LvalueRef::bind(&raw mut (*is)), c);
        if std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
            &raw const (*(*((std_basic_istream_char__std_char_traits_char__::operator_shr_16(
                LvalueRef::bind(&raw mut (*is)),
                LvalueRef::bind(&mut re),
            ))
            .as_ptr()
                as *mut std_basic_istream_char__std_char_traits_char__))
                .__vbase_ptr),
        )) {
            {
                temporary!(__tmp_101: f64 = ZeroInitialization::zero_init());
                (*value) = {
                    let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                    std_complex_double_::constructor_1(
                        &raw mut __v,
                        LvalueRef::bind(&re),
                        LvalueRef::bind(temporary!(__tmp_101 = 0_f64)),
                    );
                    __v
                }
            };
        }
        return LvalueRef::bind(is);
    }
    if std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
        &raw const (*(*(({
            let _in_: *mut std_basic_istream_char__std_char_traits_char__ =
                &mut (*((std_basic_istream_char__std_char_traits_char__::operator_shr_16(
                    LvalueRef::bind(&raw mut (*is)),
                    LvalueRef::bind(&mut re),
                ))
                .as_ptr()
                    as *mut std_basic_istream_char__std_char_traits_char__));
            operator_shr_130(LvalueRef::bind(_in_), LvalueRef::bind(&mut c))
        })
        .as_ptr() as *mut std_basic_istream_char__std_char_traits_char__))
            .__vbase_ptr),
    )) {
        return LvalueRef::bind(is);
    }
    if {
        temporary!(__tmp_102: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_102 = std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
                    ')' as libc::c_char,
                )
            );
            char_traits_eq_90(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_102))
        }
    } {
        {
            temporary!(__tmp_103: f64 = ZeroInitialization::zero_init());
            (*value) = {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(&re),
                    LvalueRef::bind(temporary!(__tmp_103 = 0_f64)),
                );
                __v
            }
        };
        return LvalueRef::bind(is);
    }
    if {
        temporary!(__tmp_104: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_104 = std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
                    ',' as libc::c_char,
                )
            );
            char_traits_eq_90(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_104))
        }
    } {
        let mut im: f64 = 0_f64;
        if std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
            &raw const (*(*(({
                let _in_: *mut std_basic_istream_char__std_char_traits_char__ =
                    &mut (*((std_basic_istream_char__std_char_traits_char__::operator_shr_16(
                        LvalueRef::bind(&raw mut (*is)),
                        LvalueRef::bind(&mut im),
                    ))
                    .as_ptr()
                        as *mut std_basic_istream_char__std_char_traits_char__));
                operator_shr_130(LvalueRef::bind(_in_), LvalueRef::bind(&mut c))
            })
            .as_ptr()
                as *mut std_basic_istream_char__std_char_traits_char__))
                .__vbase_ptr),
        )) {
            return LvalueRef::bind(is);
        }
        if {
            temporary!(__tmp_105: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_105 = std_basic_ios_char__std_char_traits_char__::widen(
                        LvalueRef::bind(&raw const (*(*is).__vbase_ptr)),
                        ')' as libc::c_char,
                    )
                );
                char_traits_eq_90(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_105))
            }
        } {
            (*value) = {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(&re),
                    LvalueRef::bind(&im),
                );
                __v
            };
            return LvalueRef::bind(is);
        }
    }
    std_basic_istream_char__std_char_traits_char__::putback(LvalueRef::bind(&raw mut (*is)), c);
    std_basic_ios_char__std_char_traits_char__::setstate(
        LvalueRef::bind(&raw mut (*(*is).__vbase_ptr)),
        4 as std__Ios_Iostate,
    );
    return LvalueRef::bind(is);
}
pub unsafe fn operator_shl_143(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std_complex_double_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std_complex_double_;
    if (std_ios_base::width_11(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)))
        == (0_isize)
    {
        {
            let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                    &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
                        LvalueRef::bind(
                            &raw mut (*(({
                                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = os;
                                operator_shl_128(LvalueRef::bind(_out), '(' as libc::c_char)
                            })
                            .as_ptr()
                                as *mut std_basic_ostream_char__std_char_traits_char__)),
                        ),
                        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_128(LvalueRef::bind(_out), ',' as libc::c_char)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            return LvalueRef::bind(
                &mut (*(({
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
                            LvalueRef::bind(&raw mut (*__chain0)),
                            std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
                        ))
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_128(LvalueRef::bind(_out), ')' as libc::c_char)
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__)),
            );
        }
    }
    object!(
        str,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    std_ios_base::flags_5(
        LvalueRef::bind(&raw mut (*str.__vbase_ptr).__base),
        std_ios_base::flags_4(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)),
    );
    std_ios_base::precision_10(
        LvalueRef::bind(&raw mut (*str.__vbase_ptr).__base),
        std_ios_base::precision_9(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)),
    );
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
                    LvalueRef::bind(
                        &raw mut (*(({
                            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut str.__base;
                            operator_shl_128(LvalueRef::bind(_out), '(' as libc::c_char)
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__)),
                    ),
                    std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_128(LvalueRef::bind(_out), ',' as libc::c_char)
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
                    LvalueRef::bind(&raw mut (*__chain0)),
                    std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_128(LvalueRef::bind(_out), ')' as libc::c_char)
        };
    }
    return LvalueRef::bind({
        temporary!(__tmp_106: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = os;
            temporary!(
                __tmp_106,
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12(
                    LvalueRef::bind(&raw const str),
                    &raw mut __tmp_106,
                )
            );
            operator_shl_129(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_106))
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
    });
}
pub unsafe fn operator_shl_144(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std_complex_float_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std_complex_float_;
    if (std_ios_base::width_11(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)))
        == (0_isize)
    {
        {
            let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                    &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_15(
                        LvalueRef::bind(
                            &raw mut (*(({
                                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = os;
                                operator_shl_128(LvalueRef::bind(_out), '(' as libc::c_char)
                            })
                            .as_ptr()
                                as *mut std_basic_ostream_char__std_char_traits_char__)),
                        ),
                        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_128(LvalueRef::bind(_out), ',' as libc::c_char)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            return LvalueRef::bind(
                &mut (*(({
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_15(
                            LvalueRef::bind(&raw mut (*__chain0)),
                            std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
                        ))
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_128(LvalueRef::bind(_out), ')' as libc::c_char)
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__)),
            );
        }
    }
    object!(
        str,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    std_ios_base::flags_5(
        LvalueRef::bind(&raw mut (*str.__vbase_ptr).__base),
        std_ios_base::flags_4(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)),
    );
    std_ios_base::precision_10(
        LvalueRef::bind(&raw mut (*str.__vbase_ptr).__base),
        std_ios_base::precision_9(LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base)),
    );
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_15(
                    LvalueRef::bind(
                        &raw mut (*(({
                            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut str.__base;
                            operator_shl_128(LvalueRef::bind(_out), '(' as libc::c_char)
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__)),
                    ),
                    std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_128(LvalueRef::bind(_out), ',' as libc::c_char)
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_15(
                    LvalueRef::bind(&raw mut (*__chain0)),
                    std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_128(LvalueRef::bind(_out), ')' as libc::c_char)
        };
    }
    return LvalueRef::bind({
        temporary!(__tmp_107: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = os;
            temporary!(
                __tmp_107,
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12(
                    LvalueRef::bind(&raw const str),
                    &raw mut __tmp_107,
                )
            );
            operator_shl_129(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_107))
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
    });
}
pub unsafe fn __cpp2rust_abs_145(value: LvalueRef<Const<std_complex_float_>>) -> f32 {
    let value = value.as_ptr() as *const std_complex_float_;
    return libcc2rs::c_cabsf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_arg_146(value: LvalueRef<Const<std_complex_float_>>) -> f32 {
    let value = value.as_ptr() as *const std_complex_float_;
    return libcc2rs::c_cargf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_pow_147(
    x: LvalueRef<Const<std_complex_float_>>,
    y: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let x = x.as_ptr() as *const std_complex_float_;
    let y = y.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_cpowf(
        ::libcc2rs::Complex::new(
            std_complex_float_::real_4(LvalueRef::bind(&raw const (*x))),
            std_complex_float_::imag_5(LvalueRef::bind(&raw const (*x))),
        ),
        ::libcc2rs::Complex::new(
            std_complex_float_::real_4(LvalueRef::bind(&raw const (*y))),
            std_complex_float_::imag_5(LvalueRef::bind(&raw const (*y))),
        ),
    );
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_abs_148(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return libcc2rs::c_cabs(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_arg_149(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return libcc2rs::c_carg(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_pow_150(
    x: LvalueRef<Const<std_complex_double_>>,
    y: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let x = x.as_ptr() as *const std_complex_double_;
    let y = y.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cpow(
        ::libcc2rs::Complex::new(
            std_complex_double_::real_4(LvalueRef::bind(&raw const (*x))),
            std_complex_double_::imag_5(LvalueRef::bind(&raw const (*x))),
        ),
        ::libcc2rs::Complex::new(
            std_complex_double_::real_4(LvalueRef::bind(&raw const (*y))),
            std_complex_double_::imag_5(LvalueRef::bind(&raw const (*y))),
        ),
    );
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_exp_151(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_cexpf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_exp_152(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cexp(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn exp_153(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_exp_151(LvalueRef::bind(value));
}
pub unsafe fn exp_154(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_exp_152(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_log_155(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_clogf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_log_156(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_clog(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn log_157(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_log_155(LvalueRef::bind(value));
}
pub unsafe fn log_158(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_log_156(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_sqrt_159(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_csqrtf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_sqrt_160(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_csqrt(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn sqrt_161(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_sqrt_159(LvalueRef::bind(value));
}
pub unsafe fn sqrt_162(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_sqrt_160(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_sin_163(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_csinf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_sin_164(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_csin(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn sin_165(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_sin_163(LvalueRef::bind(value));
}
pub unsafe fn sin_166(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_sin_164(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_cos_167(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_ccosf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_cos_168(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_ccos(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn cos_169(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_cos_167(LvalueRef::bind(value));
}
pub unsafe fn cos_170(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_cos_168(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_tan_171(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_ctanf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_tan_172(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_ctan(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn tan_173(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_tan_171(LvalueRef::bind(value));
}
pub unsafe fn tan_174(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_tan_172(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_sinh_175(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_csinhf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_sinh_176(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_csinh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn sinh_177(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_sinh_175(LvalueRef::bind(value));
}
pub unsafe fn sinh_178(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_sinh_176(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_cosh_179(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_ccoshf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_cosh_180(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_ccosh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn cosh_181(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_cosh_179(LvalueRef::bind(value));
}
pub unsafe fn cosh_182(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_cosh_180(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_tanh_183(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_ctanhf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_tanh_184(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_ctanh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn tanh_185(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_tanh_183(LvalueRef::bind(value));
}
pub unsafe fn tanh_186(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_tanh_184(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_asin_187(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_casinf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_asin_188(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_casin(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn asin_189(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_asin_187(LvalueRef::bind(value));
}
pub unsafe fn asin_190(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_asin_188(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_acos_191(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_cacosf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_acos_192(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cacos(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn acos_193(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_acos_191(LvalueRef::bind(value));
}
pub unsafe fn acos_194(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_acos_192(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_atan_195(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_catanf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_atan_196(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_catan(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn atan_197(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_atan_195(LvalueRef::bind(value));
}
pub unsafe fn atan_198(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_atan_196(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_asinh_199(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_casinhf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_asinh_200(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_casinh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn asinh_201(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_asinh_199(LvalueRef::bind(value));
}
pub unsafe fn asinh_202(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_asinh_200(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_acosh_203(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_cacoshf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_acosh_204(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cacosh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn acosh_205(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_acosh_203(LvalueRef::bind(value));
}
pub unsafe fn acosh_206(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_acosh_204(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_atanh_207(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_catanhf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_atanh_208(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_catanh(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn atanh_209(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_atanh_207(LvalueRef::bind(value));
}
pub unsafe fn atanh_210(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_atanh_208(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_proj_211(
    value: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    let result: ::libcc2rs::Complex<f32> = libcc2rs::c_cprojf(::libcc2rs::Complex::new(
        std_complex_float_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
        std_complex_float_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_proj_212(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cproj(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn proj_213(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_proj_212(LvalueRef::bind(value));
}
pub unsafe fn proj_214(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_proj_211(LvalueRef::bind(value));
}
pub unsafe fn abs_215(value: LvalueRef<Const<std_complex_float_>>) -> f32 {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_abs_145(LvalueRef::bind(value));
}
pub unsafe fn abs_216(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_abs_148(LvalueRef::bind(value));
}
pub unsafe fn arg_217(value: LvalueRef<Const<std_complex_float_>>) -> f32 {
    let value = value.as_ptr() as *const std_complex_float_;
    return __cpp2rust_arg_146(LvalueRef::bind(value));
}
pub unsafe fn arg_218(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_arg_149(LvalueRef::bind(value));
}
pub unsafe fn norm_219(value: LvalueRef<Const<std_complex_float_>>) -> f32 {
    let value = value.as_ptr() as *const std_complex_float_;
    let re: f32 = std_complex_float_::real_4(LvalueRef::bind(&raw const (*value)));
    let im: f32 = std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value)));
    return ((re) * (re)) + ((im) * (im));
}
pub unsafe fn norm_220(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    let re: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*value)));
    let im: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value)));
    return ((re) * (re)) + ((im) * (im));
}
pub unsafe fn conj_221(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return {
        temporary!(__tmp_108: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_109: f32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
            std_complex_float_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_108 = std_complex_float_::real_4(LvalueRef::bind(&raw const (*value)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_109 = -std_complex_float_::imag_5(LvalueRef::bind(&raw const (*value)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn conj_222(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_110: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_111: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_110 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*value)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_111 = -std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn polar_223(
    rho: LvalueRef<Const<f32>>,
    theta: LvalueRef<Const<f32>>,
) -> std_complex_float_ {
    let rho = rho.as_ptr() as *const f32;
    let theta = theta.as_ptr() as *const f32;
    return {
        temporary!(__tmp_112: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_113: f32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
            std_complex_float_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_112 = (*rho) * ((*theta).cos()))),
                LvalueRef::bind(temporary!(__tmp_113 = (*rho) * ((*theta).sin()))),
            );
            __v
        }
    };
}
pub unsafe fn polar_224(
    rho: LvalueRef<Const<f64>>,
    theta: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let rho = rho.as_ptr() as *const f64;
    let theta = theta.as_ptr() as *const f64;
    return {
        temporary!(__tmp_114: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_115: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_114 = (*rho) * ((*theta).cos()))),
                LvalueRef::bind(temporary!(__tmp_115 = (*rho) * ((*theta).sin()))),
            );
            __v
        }
    };
}
pub unsafe fn log10_225(value: LvalueRef<Const<std_complex_float_>>) -> std_complex_float_ {
    let value = value.as_ptr() as *const std_complex_float_;
    return {
        temporary!(__tmp_116: std_complex_float_ = ZeroInitialization::zero_init());
        temporary!(__tmp_117: f32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_116 = log_157(LvalueRef::bind(value),));
            temporary!(__tmp_117 = (10_f32).ln());
            operator_div_140(
                LvalueRef::bind(&mut __tmp_116),
                LvalueRef::bind(&mut __tmp_117),
            )
        }
    };
}
pub unsafe fn log10_226(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_118: std_complex_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_119: f64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_118 = log_158(LvalueRef::bind(value),));
            temporary!(__tmp_119 = (10_f64).ln());
            operator_div_141(
                LvalueRef::bind(&mut __tmp_118),
                LvalueRef::bind(&mut __tmp_119),
            )
        }
    };
}
pub unsafe fn pow_227(
    x: LvalueRef<Const<std_complex_float_>>,
    y: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let x = x.as_ptr() as *const std_complex_float_;
    let y = y.as_ptr() as *const std_complex_float_;
    return __cpp2rust_pow_147(LvalueRef::bind(x), LvalueRef::bind(y));
}
pub unsafe fn pow_228(
    x: LvalueRef<Const<std_complex_double_>>,
    y: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let x = x.as_ptr() as *const std_complex_double_;
    let y = y.as_ptr() as *const std_complex_double_;
    return __cpp2rust_pow_150(LvalueRef::bind(x), LvalueRef::bind(y));
}
pub unsafe fn __cpp2rust_power_229(mut x: std_complex_float_, mut n: u32) -> std_complex_float_ {
    object!(result, std_complex_float_, |result| {
        temporary!(__tmp_120: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_121: f32 = ZeroInitialization::zero_init());
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            (result).write(x);
        } else {
            std_complex_float_::constructor_1(
                result,
                LvalueRef::bind(temporary!(__tmp_120 = 1_f32)),
                LvalueRef::bind(temporary!(__tmp_121 = 0_f32)),
            );
        }
    });
    'loop_: while ({
        n = (n).wrapping_div(2_u32);
        n
    }) != (0_u32)
    {
        {
            let _other: *const std_complex_float_ = &x;
            std_complex_float_::operator_mul_assign_16_float(
                LvalueRef::bind(&raw mut x),
                LvalueRef::bind(_other),
            )
        };
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            std_complex_float_::operator_mul_assign_16_float(
                LvalueRef::bind(&raw mut result),
                LvalueRef::bind(&x),
            );
        }
    }
    return result;
}
pub unsafe fn __cpp2rust_power_230(mut x: std_complex_double_, mut n: u32) -> std_complex_double_ {
    object!(result, std_complex_double_, |result| {
        temporary!(__tmp_122: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_123: f64 = ZeroInitialization::zero_init());
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            (result).write(x);
        } else {
            std_complex_double_::constructor_1(
                result,
                LvalueRef::bind(temporary!(__tmp_122 = 1_f64)),
                LvalueRef::bind(temporary!(__tmp_123 = 0_f64)),
            );
        }
    });
    'loop_: while ({
        n = (n).wrapping_div(2_u32);
        n
    }) != (0_u32)
    {
        {
            let _other: *const std_complex_double_ = &x;
            std_complex_double_::operator_mul_assign_16_double(
                LvalueRef::bind(&raw mut x),
                LvalueRef::bind(_other),
            )
        };
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            std_complex_double_::operator_mul_assign_16_double(
                LvalueRef::bind(&raw mut result),
                LvalueRef::bind(&x),
            );
        }
    }
    return result;
}
pub unsafe fn pow_231(x: LvalueRef<Const<std_complex_float_>>, mut n: i32) -> std_complex_float_ {
    let x = x.as_ptr() as *const std_complex_float_;
    return {
        temporary!(__tmp_125: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_126: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_124: std_complex_float_ = ZeroInitialization::zero_init());
        temporary!(__tmp_127: std_complex_float_ = ZeroInitialization::zero_init());
        if (n) < (0) {
            {
                temporary!(
                    __tmp_124,
                    std_complex_float_::constructor_1(
                        &raw mut __tmp_124,
                        LvalueRef::bind(temporary!(__tmp_125 = 1_f32)),
                        LvalueRef::bind(temporary!(__tmp_126 = 0_f32))
                    )
                );
                temporary!(__tmp_127 = __cpp2rust_power_229(*x, (n as u32).wrapping_neg(),));
                operator_div_139(
                    LvalueRef::bind(&mut __tmp_124),
                    LvalueRef::bind(&mut __tmp_127),
                )
            }
        } else {
            __cpp2rust_power_229(*x, n as u32)
        }
    };
}
pub unsafe fn pow_232(x: LvalueRef<Const<std_complex_double_>>, mut n: i32) -> std_complex_double_ {
    let x = x.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_129: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_130: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_128: std_complex_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_131: std_complex_double_ = ZeroInitialization::zero_init());
        if (n) < (0) {
            {
                temporary!(
                    __tmp_128,
                    std_complex_double_::constructor_1(
                        &raw mut __tmp_128,
                        LvalueRef::bind(temporary!(__tmp_129 = 1_f64)),
                        LvalueRef::bind(temporary!(__tmp_130 = 0_f64))
                    )
                );
                temporary!(__tmp_131 = __cpp2rust_power_230(*x, (n as u32).wrapping_neg(),));
                operator_div_138(
                    LvalueRef::bind(&mut __tmp_128),
                    LvalueRef::bind(&mut __tmp_131),
                )
            }
        } else {
            __cpp2rust_power_230(*x, n as u32)
        }
    };
}
pub unsafe fn pow_233(
    x: LvalueRef<Const<std_complex_float_>>,
    y: LvalueRef<Const<f32>>,
) -> std_complex_float_ {
    let x = x.as_ptr() as *const std_complex_float_;
    let y = y.as_ptr() as *const f32;
    if ((std_complex_float_::imag_5(LvalueRef::bind(&raw const (*x)))) == (0_f32))
        && ((std_complex_float_::real_4(LvalueRef::bind(&raw const (*x)))) > (0_f32))
    {
        return {
            temporary!(__tmp_132: f32 = ZeroInitialization::zero_init());
            temporary!(__tmp_133: f32 = ZeroInitialization::zero_init());
            {
                let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
                std_complex_float_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_132 = (std_complex_float_::real_4(LvalueRef::bind(&raw const (*x)),))
                            .powf(*y)
                    )),
                    LvalueRef::bind(temporary!(__tmp_133 = 0_f32)),
                );
                __v
            }
        };
    }
    let t: std_complex_float_ = log_157(LvalueRef::bind(x));
    return {
        temporary!(__tmp_134: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_135: f32 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_134 =
                    ((*y) * (std_complex_float_::real_4(LvalueRef::bind(&raw const t),))).exp()
            );
            temporary!(
                __tmp_135 = (*y) * (std_complex_float_::imag_5(LvalueRef::bind(&raw const t),))
            );
            polar_223(
                LvalueRef::bind(&mut __tmp_134),
                LvalueRef::bind(&mut __tmp_135),
            )
        }
    };
}
pub unsafe fn pow_234(
    x: LvalueRef<Const<std_complex_double_>>,
    y: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let x = x.as_ptr() as *const std_complex_double_;
    let y = y.as_ptr() as *const f64;
    if ((std_complex_double_::imag_5(LvalueRef::bind(&raw const (*x)))) == (0_f64))
        && ((std_complex_double_::real_4(LvalueRef::bind(&raw const (*x)))) > (0_f64))
    {
        return {
            temporary!(__tmp_136: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_137: f64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_136 =
                            (std_complex_double_::real_4(LvalueRef::bind(&raw const (*x)),))
                                .powf(*y)
                    )),
                    LvalueRef::bind(temporary!(__tmp_137 = 0_f64)),
                );
                __v
            }
        };
    }
    let t: std_complex_double_ = log_158(LvalueRef::bind(x));
    return {
        temporary!(__tmp_138: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_139: f64 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_138 =
                    ((*y) * (std_complex_double_::real_4(LvalueRef::bind(&raw const t),))).exp()
            );
            temporary!(
                __tmp_139 = (*y) * (std_complex_double_::imag_5(LvalueRef::bind(&raw const t),))
            );
            polar_224(
                LvalueRef::bind(&mut __tmp_138),
                LvalueRef::bind(&mut __tmp_139),
            )
        }
    };
}
pub unsafe fn pow_235(
    x: LvalueRef<Const<f32>>,
    y: LvalueRef<Const<std_complex_float_>>,
) -> std_complex_float_ {
    let x = x.as_ptr() as *const f32;
    let y = y.as_ptr() as *const std_complex_float_;
    return {
        temporary!(__tmp_140: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_141: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_143: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_142: std_complex_float_ = ZeroInitialization::zero_init());
        if (*x) > (0_f32) {
            {
                temporary!(
                    __tmp_140 =
                        (*x).powf(std_complex_float_::real_4(LvalueRef::bind(&raw const (*y)),))
                );
                temporary!(
                    __tmp_141 = (std_complex_float_::imag_5(LvalueRef::bind(&raw const (*y)),))
                        * ((*x).ln())
                );
                polar_223(
                    LvalueRef::bind(&mut __tmp_140),
                    LvalueRef::bind(&mut __tmp_141),
                )
            }
        } else {
            {
                temporary!(
                    __tmp_142,
                    std_complex_float_::constructor_1(
                        &raw mut __tmp_142,
                        LvalueRef::bind(x),
                        LvalueRef::bind(temporary!(__tmp_143 = 0_f32))
                    )
                );
                pow_227(LvalueRef::bind(&mut __tmp_142), LvalueRef::bind(y))
            }
        }
    };
}
pub unsafe fn pow_236(
    x: LvalueRef<Const<f64>>,
    y: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let x = x.as_ptr() as *const f64;
    let y = y.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_144: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_145: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_147: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_146: std_complex_double_ = ZeroInitialization::zero_init());
        if (*x) > (0_f64) {
            {
                temporary!(
                    __tmp_144 = (*x).powf(std_complex_double_::real_4(LvalueRef::bind(
                        &raw const (*y)
                    ),))
                );
                temporary!(
                    __tmp_145 = (std_complex_double_::imag_5(LvalueRef::bind(&raw const (*y)),))
                        * ((*x).ln())
                );
                polar_224(
                    LvalueRef::bind(&mut __tmp_144),
                    LvalueRef::bind(&mut __tmp_145),
                )
            }
        } else {
            {
                temporary!(
                    __tmp_146,
                    std_complex_double_::constructor_1(
                        &raw mut __tmp_146,
                        LvalueRef::bind(x),
                        LvalueRef::bind(temporary!(__tmp_147 = 0_f64))
                    )
                );
                pow_228(LvalueRef::bind(&mut __tmp_146), LvalueRef::bind(y))
            }
        }
    };
}
pub unsafe fn real_237(mut value: i32) -> f64 {
    return value as f64;
}
pub unsafe fn imag_238(mut _a0: f64) -> f64 {
    return 0_f64;
}
pub unsafe fn arg_239(mut value: i32) -> f64 {
    return {
        temporary!(__tmp_149: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_150: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_148: std_complex_double_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_148,
                std_complex_double_::constructor_1(
                    &raw mut __tmp_148,
                    LvalueRef::bind(temporary!(__tmp_149 = value as f64)),
                    LvalueRef::bind(temporary!(__tmp_150 = 0_f64))
                )
            );
            arg_218(LvalueRef::bind(&mut __tmp_148))
        }
    };
}
pub unsafe fn norm_240(mut value: i32) -> f64 {
    return (value as f64) * (value as f64);
}
pub unsafe fn conj_241(mut value: f32) -> std_complex_float_ {
    return {
        temporary!(__tmp_151: f32 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_float_ = ZeroInitialization::zero_init();
            std_complex_float_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(&value),
                LvalueRef::bind(temporary!(__tmp_151 = -0_f32)),
            );
            __v
        }
    };
}
pub unsafe fn proj_242(mut value: i32) -> std_complex_double_ {
    return {
        temporary!(__tmp_153: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_154: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_152: std_complex_double_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_152,
                std_complex_double_::constructor_1(
                    &raw mut __tmp_152,
                    LvalueRef::bind(temporary!(__tmp_153 = value as f64)),
                    LvalueRef::bind(temporary!(__tmp_154 = 0_f64))
                )
            );
            proj_213(LvalueRef::bind(&mut __tmp_152))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_set_width {
    pub width: i32,
}
impl std___cpp2rust_set_width {
    pub unsafe fn apply(this: LvalueRef<Const<Self>>, stream: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *const std___cpp2rust_set_width;
        let stream = stream.as_ptr() as *mut std_ios_base;
        std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), (*this).width as isize);
    }
}
pub unsafe fn operator_shl_243(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_width>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std___cpp2rust_set_width;
    std___cpp2rust_set_width::apply(
        LvalueRef::bind(&raw const (*value)),
        LvalueRef::bind(&mut (*(*stream).__vbase_ptr).__base),
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn setw_244(mut width: i32) -> std___cpp2rust_set_width {
    return std___cpp2rust_set_width { width: width };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_set_precision {
    pub precision: i32,
}
impl std___cpp2rust_set_precision {
    pub unsafe fn apply(this: LvalueRef<Const<Self>>, stream: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *const std___cpp2rust_set_precision;
        let stream = stream.as_ptr() as *mut std_ios_base;
        std_ios_base::precision_10(
            LvalueRef::bind(&raw mut (*stream)),
            (*this).precision as isize,
        );
    }
}
pub unsafe fn operator_shl_245(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_precision>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std___cpp2rust_set_precision;
    std___cpp2rust_set_precision::apply(
        LvalueRef::bind(&raw const (*value)),
        LvalueRef::bind(&mut (*(*stream).__vbase_ptr).__base),
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn setprecision_246(mut precision: i32) -> std___cpp2rust_set_precision {
    return std___cpp2rust_set_precision {
        precision: precision,
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    file_: *mut ::libc::FILE,
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            uflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            pbackfail: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
        };
    pub unsafe fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_stdio_buffer_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut file: *mut ::libc::FILE) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write(file);
        (&raw mut (*this).last_).write(-1_i32);
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return if (libc::fflush((*this).file_)) == (0) {
            0
        } else {
            -1_i32
        };
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut read: isize = (c_fread(
            chars as *mut ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
        (*this).last_ = if (read) > (0_isize) {
            ((*chars.offset(((read) - (1_isize)) as isize)) as u8) as i32
        } else {
            -1_i32
        };
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut c: i32 = libc::fgetc((*this).file_);
        return if (c) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(c, (*this).file_)
        };
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        (*this).last_ = libc::fgetc((*this).file_);
        return (*this).last_;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut back: i32 = if (c) == (-1_i32) { (*this).last_ } else { c };
        (*this).last_ = -1_i32;
        return if (back) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(back, (*this).file_)
        };
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return (c_fwrite(
            chars as *const ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        if (c) == (-1_i32) {
            return if (libc::fflush((*this).file_)) == (0) {
                0
            } else {
                -1_i32
            };
        }
        return libc::fputc(c, (*this).file_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
}
pub static mut __cpp2rust_cout_buffer_247: std::cell::LazyCell<
    Box<std___cpp2rust_stdio_buffer_char_>,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std___cpp2rust_stdio_buffer_char_> = {
            let mut __v: Box<std___cpp2rust_stdio_buffer_char_> =
                Box::new(ZeroInitialization::zero_init());
            std___cpp2rust_stdio_buffer_char_::constructor_1(&raw mut *__v, c_stdout());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_247),
            ))
        });
        __static
    }
});
pub static mut cout_249: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_247,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249),
                ))
            });
            __static
        }
    });
pub unsafe fn functions_250() {
    let mut values: [std_complex_float_; 4] = ZeroInitialization::zero_init();
    {
        temporary!(__tmp_155: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_156: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_157: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_158: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_159: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_160: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_161: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_162: f32 = ZeroInitialization::zero_init());
        {
            std_complex_float_::constructor_1(
                &raw mut (*&raw mut values)[0],
                LvalueRef::bind(temporary!(__tmp_155 = 1.5_f64 as f32)),
                LvalueRef::bind(temporary!(__tmp_156 = -0.5_f64 as f32)),
            );
            std_complex_float_::constructor_1(
                &raw mut (*&raw mut values)[1],
                LvalueRef::bind(temporary!(__tmp_157 = -2_i32 as f32)),
                LvalueRef::bind(temporary!(__tmp_158 = 0_f32)),
            );
            std_complex_float_::constructor_1(
                &raw mut (*&raw mut values)[2],
                LvalueRef::bind(temporary!(__tmp_159 = 0_f32)),
                LvalueRef::bind(temporary!(__tmp_160 = 3_f32)),
            );
            std_complex_float_::constructor_1(
                &raw mut (*&raw mut values)[3],
                LvalueRef::bind(temporary!(__tmp_161 = -0.25_f64 as f32)),
                LvalueRef::bind(temporary!(__tmp_162 = 2_f32)),
            );
        }
    };
    {
        let mut __begin0: *const std_complex_float_ = values.as_ptr();
        let mut __end0: *const std_complex_float_ = values.as_ptr().offset((4_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut z: std_complex_float_ = *__begin0;
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_163: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_164: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_165: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_163 = exp_153(LvalueRef::bind(&z),));
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_163),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_164 = log_157(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_164))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_165 = log10_225(LvalueRef::bind(&z),));
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_165))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    temporary!(__tmp_166: std_complex_float_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                            temporary!(__tmp_166 = sqrt_161(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_166))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_167: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_168: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_169: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_167 = sin_165(LvalueRef::bind(&z),));
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_167),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_168 = cos_169(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_168))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_169 = tan_173(LvalueRef::bind(&z),));
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_169))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_170: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_171: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_172: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        __chain0;
                                    temporary!(__tmp_170 = asin_189(LvalueRef::bind(&z),));
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_170),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_171 = acos_193(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_171))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_172 = atan_197(LvalueRef::bind(&z),));
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_172))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                    operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_173: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_174: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_175: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_173 = sinh_177(LvalueRef::bind(&z),));
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_173),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_174 = cosh_181(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_174))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_175 = tanh_185(LvalueRef::bind(&z),));
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_175))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_176: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_177: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_178: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        __chain0;
                                    temporary!(__tmp_176 = asinh_201(LvalueRef::bind(&z),));
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_176),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_177 = acosh_205(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_177))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_178 = atanh_209(LvalueRef::bind(&z),));
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_178))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                    operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            }
            {
                let __chain0 : *mut std_basic_ostream_char__std_char_traits_char__ = & mut ( * ((  { let __object = &raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_15 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249)) ) , abs_215 ( LvalueRef ::bind ( & z ) , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_128 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: f32  = arg_217 ( LvalueRef ::bind ( & z ) , ) ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_15 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_179: std_complex_float_ = ZeroInitialization::zero_init());
                    & mut ( * ((  { let _os: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_15 ( LvalueRef::bind(&raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = __chain0 ; operator_shl_128 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , norm_219 ( LvalueRef ::bind ( & z ) , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_179 = conj_221 ( LvalueRef ::bind ( & z ) , ) ); operator_shl_144 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( & mut __tmp_179 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
                };
                {
                    temporary!(__tmp_180: std_complex_float_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                            temporary!(__tmp_180 = proj_214(LvalueRef::bind(&z),));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_180))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_181: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_183: f32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_182: std_complex_float_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_185: f32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_184: std_complex_float_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(
                                        __tmp_181 = {
                                            let _x: *const std_complex_float_ = &z;
                                            let _y: *const std_complex_float_ = &z;
                                            pow_227(LvalueRef::bind(_x), LvalueRef::bind(_y))
                                        }
                                    );
                                    operator_shl_144(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_181),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(
                                __tmp_182 = {
                                    temporary!(__tmp_183 = 2_f32);
                                    pow_233(LvalueRef::bind(&z), LvalueRef::bind(&mut __tmp_183))
                                }
                            );
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_182))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(
                            __tmp_184 = {
                                temporary!(__tmp_185 = 2_f32);
                                pow_235(LvalueRef::bind(&mut __tmp_185), LvalueRef::bind(&z))
                            }
                        );
                        operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_184))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    temporary!(__tmp_186: std_complex_float_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                            temporary!(__tmp_186 = pow_231(LvalueRef::bind(&z), 3,));
                            operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_186))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
        }
    }
}
pub unsafe fn functions_251() {
    let mut values: [std_complex_double_; 4] = ZeroInitialization::zero_init();
    {
        temporary!(__tmp_187: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_188: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_189: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_190: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_191: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_192: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_193: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_194: f64 = ZeroInitialization::zero_init());
        {
            std_complex_double_::constructor_1(
                &raw mut (*&raw mut values)[0],
                LvalueRef::bind(temporary!(__tmp_187 = 1.5_f64)),
                LvalueRef::bind(temporary!(__tmp_188 = -0.5_f64)),
            );
            std_complex_double_::constructor_1(
                &raw mut (*&raw mut values)[1],
                LvalueRef::bind(temporary!(__tmp_189 = -2_i32 as f64)),
                LvalueRef::bind(temporary!(__tmp_190 = 0_f64)),
            );
            std_complex_double_::constructor_1(
                &raw mut (*&raw mut values)[2],
                LvalueRef::bind(temporary!(__tmp_191 = 0_f64)),
                LvalueRef::bind(temporary!(__tmp_192 = 3_f64)),
            );
            std_complex_double_::constructor_1(
                &raw mut (*&raw mut values)[3],
                LvalueRef::bind(temporary!(__tmp_193 = -0.25_f64)),
                LvalueRef::bind(temporary!(__tmp_194 = 2_f64)),
            );
        }
    };
    {
        let mut __begin0: *const std_complex_double_ = values.as_ptr();
        let mut __end0: *const std_complex_double_ = values.as_ptr().offset((4_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut z: std_complex_double_ = *__begin0;
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_195: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_196: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_197: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_195 = exp_154(LvalueRef::bind(&z),));
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_195),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_196 = log_158(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_196))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_197 = log10_226(LvalueRef::bind(&z),));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_197))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    temporary!(__tmp_198: std_complex_double_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                            temporary!(__tmp_198 = sqrt_162(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_198))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_199: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_200: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_201: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_199 = sin_166(LvalueRef::bind(&z),));
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_199),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_200 = cos_170(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_200))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_201 = tan_174(LvalueRef::bind(&z),));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_201))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_202: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_203: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_204: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        __chain0;
                                    temporary!(__tmp_202 = asin_190(LvalueRef::bind(&z),));
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_202),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_203 = acos_194(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_203))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_204 = atan_198(LvalueRef::bind(&z),));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_204))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                    operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_205: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_206: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_207: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(__tmp_205 = sinh_178(LvalueRef::bind(&z),));
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_205),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_206 = cosh_182(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_206))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_207 = tanh_186(LvalueRef::bind(&z),));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_207))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_208: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_209: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_210: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        __chain0;
                                    temporary!(__tmp_208 = asinh_202(LvalueRef::bind(&z),));
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_208),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(__tmp_209 = acosh_206(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_209))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(__tmp_210 = atanh_210(LvalueRef::bind(&z),));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_210))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                    operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            }
            {
                let __chain0 : *mut std_basic_ostream_char__std_char_traits_char__ = & mut ( * ((  { let __object = &raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249)) ) , abs_216 ( LvalueRef ::bind ( & z ) , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_128 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; let _value: f64  = arg_218 ( LvalueRef ::bind ( & z ) , ) ; std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(__object) , _value , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_211: std_complex_double_ = ZeroInitialization::zero_init());
                    & mut ( * ((  { let _os: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = __chain0 ; operator_shl_128 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , norm_220 ( LvalueRef ::bind ( & z ) , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_211 = conj_222 ( LvalueRef ::bind ( & z ) , ) ); operator_shl_143 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( & mut __tmp_211 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
                };
                {
                    temporary!(__tmp_212: std_complex_double_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                            temporary!(__tmp_212 = proj_213(LvalueRef::bind(&z),));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_212))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
            {
                let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                    temporary!(__tmp_213: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_215: f64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_214: std_complex_double_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_217: f64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_216: std_complex_double_ = ZeroInitialization::zero_init());
                    &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_249,
                                        ));
                                    temporary!(
                                        __tmp_213 = {
                                            let _x: *const std_complex_double_ = &z;
                                            let _y: *const std_complex_double_ = &z;
                                            pow_228(LvalueRef::bind(_x), LvalueRef::bind(_y))
                                        }
                                    );
                                    operator_shl_143(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(&mut __tmp_213),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            temporary!(
                                __tmp_214 = {
                                    temporary!(__tmp_215 = 2_f64);
                                    pow_234(LvalueRef::bind(&z), LvalueRef::bind(&mut __tmp_215))
                                }
                            );
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_214))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        temporary!(
                            __tmp_216 = {
                                temporary!(__tmp_217 = 2_f64);
                                pow_236(LvalueRef::bind(&mut __tmp_217), LvalueRef::bind(&z))
                            }
                        );
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_216))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__))
                };
                {
                    temporary!(__tmp_218: std_complex_double_ = ZeroInitialization::zero_init());
                    {
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                            temporary!(__tmp_218 = pow_232(LvalueRef::bind(&z), 3,));
                            operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_218))
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
                    }
                };
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    functions_250();
    functions_251();
    {
        temporary!(__tmp_219: std___cpp2rust_set_precision = ZeroInitialization::zero_init());
        {
            let _stream: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249));
            temporary!(__tmp_219 = setprecision_246(17,));
            operator_shl_245(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_219))
        }
    };
    functions_251();
    let inf: f64 = f64::INFINITY;
    object!(
        i,
        std_complex_double_::constructor_1(LvalueRef::bind(&inf), LvalueRef::bind(&inf))
    );
    object!(one, std_complex_double_, |one| {
        temporary!(__tmp_220: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_221: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            one,
            LvalueRef::bind(temporary!(__tmp_220 = 1_f64)),
            LvalueRef::bind(temporary!(__tmp_221 = 0_f64)),
        )
    });
    object!(zero, std_complex_double_, |zero| {
        temporary!(__tmp_222: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_223: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            zero,
            LvalueRef::bind(temporary!(__tmp_222 = 0_f64)),
            LvalueRef::bind(temporary!(__tmp_223 = 0_f64)),
        )
    });
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_224: std_complex_double_ = ZeroInitialization::zero_init());
            temporary!(__tmp_225: std_complex_double_ = ZeroInitialization::zero_init());
            temporary!(__tmp_226: std_complex_double_ = ZeroInitialization::zero_init());
            &mut (*(({
                let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249));
                        temporary!(
                            __tmp_224 = {
                                let _a: *const std_complex_double_ = &i;
                                operator_mul_137(LvalueRef::bind(_a), LvalueRef::bind(&one))
                            }
                        );
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_224))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(
                        __tmp_225 = {
                            let _a: *const std_complex_double_ = &one;
                            operator_div_138(LvalueRef::bind(_a), LvalueRef::bind(&zero))
                        }
                    );
                    operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_225))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                temporary!(
                    __tmp_226 = {
                        let _a: *const std_complex_double_ = &zero;
                        operator_div_138(LvalueRef::bind(_a), LvalueRef::bind(&one))
                    }
                );
                operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_226))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        };
        {
            temporary!(__tmp_227: std_complex_double_ = ZeroInitialization::zero_init());
            temporary!(__tmp_228: std_complex_double_ = ZeroInitialization::zero_init());
            {
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                        temporary!(
                            __tmp_227 = {
                                let _a: *const std_complex_double_ = &one;
                                operator_div_138(LvalueRef::bind(_a), LvalueRef::bind(&i))
                            }
                        );
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_227))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(__tmp_228 = proj_213(LvalueRef::bind(&i),));
                    operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_228))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
            }
        };
    }
    object!(
        in_,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |in_| {
            temporary!(__tmp_229: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                in_,
                LvalueRef::bind(temporary!(
                    __tmp_229 = std::slice::from_raw_parts(
                        c" 1 (2) ( 2.0 , 0.5 ) (3;".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c" 1 (2) ( 2.0 , 0.5 ) (3;".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
                8 as std__Ios_Openmode,
            )
        }
    );
    object!(a, std_complex_double_, |a| {
        temporary!(__tmp_230: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_231: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            a,
            LvalueRef::bind(temporary!(__tmp_230 = 0_f64)),
            LvalueRef::bind(temporary!(__tmp_231 = 0_f64)),
        )
    });
    object!(b, std_complex_double_, |b| {
        temporary!(__tmp_232: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_233: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            b,
            LvalueRef::bind(temporary!(__tmp_232 = 0_f64)),
            LvalueRef::bind(temporary!(__tmp_233 = 0_f64)),
        )
    });
    object!(c, std_complex_double_, |c| {
        temporary!(__tmp_234: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_235: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            c,
            LvalueRef::bind(temporary!(__tmp_234 = 0_f64)),
            LvalueRef::bind(temporary!(__tmp_235 = 0_f64)),
        )
    });
    object!(d, std_complex_double_, |d| {
        temporary!(__tmp_236: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_237: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            d,
            LvalueRef::bind(temporary!(__tmp_236 = 7_f64)),
            LvalueRef::bind(temporary!(__tmp_237 = 7_f64)),
        )
    });
    {
        let _is: *mut std_basic_istream_char__std_char_traits_char__ = &mut (*(({
            let _is: *mut std_basic_istream_char__std_char_traits_char__ = &mut (*(({
                let _is: *mut std_basic_istream_char__std_char_traits_char__ = &mut in_.__base;
                operator_shr_142(LvalueRef::bind(_is), LvalueRef::bind(&mut a))
            })
            .as_ptr()
                as *mut std_basic_istream_char__std_char_traits_char__));
            operator_shr_142(LvalueRef::bind(_is), LvalueRef::bind(&mut b))
        })
        .as_ptr()
            as *mut std_basic_istream_char__std_char_traits_char__));
        operator_shr_142(LvalueRef::bind(_is), LvalueRef::bind(&mut c))
    };
    std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
        LvalueRef::bind(
            &raw mut (*(({
                let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&a))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&b))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&c))
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__)),
        ),
        std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
            &raw const (*in_.__vbase_ptr),
        )),
    );
    {
        let _is: *mut std_basic_istream_char__std_char_traits_char__ = &mut in_.__base;
        operator_shr_142(LvalueRef::bind(_is), LvalueRef::bind(&mut d))
    };
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(
                    &raw mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249));
                        operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&d))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__)),
                ),
                std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(
                    &raw const (*in_.__vbase_ptr),
                )),
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_238: std___cpp2rust_set_width = ZeroInitialization::zero_init());
            temporary!(__tmp_239: std___cpp2rust_set_precision = ZeroInitialization::zero_init());
            temporary!(__tmp_241: f32 = ZeroInitialization::zero_init());
            temporary!(__tmp_242: f32 = ZeroInitialization::zero_init());
            temporary!(__tmp_240: std_complex_float_ = ZeroInitialization::zero_init());
            &mut (*(({
                let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _stream: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _stream: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249));
                        temporary!(__tmp_238 = setw_244(12,));
                        operator_shl_243(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_238))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(__tmp_239 = setprecision_246(3,));
                    operator_shl_245(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_239))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                temporary!(
                    __tmp_240,
                    std_complex_float_::constructor_1(
                        &raw mut __tmp_240,
                        LvalueRef::bind(temporary!(__tmp_241 = 1_f32)),
                        LvalueRef::bind(temporary!(__tmp_242 = 2_f32))
                    )
                );
                operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_240))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        };
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                operator_shl_128(LvalueRef::bind(_out), '|' as libc::c_char)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
        };
    }
    {
        let __chain0 : *mut std_basic_ostream_char__std_char_traits_char__ = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_249)) ) , real_237 ( 3 , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , imag_238 ( 2.5_f64 , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , arg_239 ( - 1_i32 , ) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
        let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_243: std_complex_float_ = ZeroInitialization::zero_init());
            temporary!(__tmp_244: std_complex_double_ = ZeroInitialization::zero_init());
            &mut (*(({
                let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
                            LvalueRef::bind(&raw mut (*__chain0)),
                            norm_240(3),
                        ))
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(__tmp_243 = conj_241(4.5_f32,));
                    operator_shl_144(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_243))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                temporary!(__tmp_244 = proj_242(2,));
                operator_shl_143(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_244))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        };
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
            operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
        };
    }
    const _: () = assert!(
        true,
        "std::is_same<decltype(std::pow(std::complex<float>(), 2.0)),\n                             std::complex<double>>::value"
    );;
    const _: () = assert!(
        true,
        "!std::is_convertible<std::complex<double>, std::complex<float>>::value"
    );;
    0
}
pub unsafe fn allocator_allocate_252(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_locale_facet {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    return <CxxAllocator<std___cpp2rust_locale_facet> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_253(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_254(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_255(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_256(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_257(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_258(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_259(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_260(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_261(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_262(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_263(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_264(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_265(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(<std___cpp2rust_locale_facet>::default());
        __p
    };
}
pub unsafe fn allocator_construct_266(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_267(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
    args: LvalueRef<Const<std___cpp2rust_locale_facet>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    let args = args.as_ptr() as *const std___cpp2rust_locale_facet;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_268(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
    args: RvalueRef<std___cpp2rust_locale_facet>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    let args = args.as_ptr() as *mut std___cpp2rust_locale_facet;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_269(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(0 as libc::c_char);
        __p
    };
}
pub unsafe fn allocator_construct_270(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_271(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_272(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: RvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_273(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_274(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_275(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
}
pub unsafe fn allocator_destroy_276(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_277(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_278(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_279(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_280(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_operator_EqualEqual_281(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_282(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_construct_124(
    __return: *mut Vec<libc::c_char>,
    mut first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    mut last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = & first ;
        operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let mut __tmp_245 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_245);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_rbegin_122(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_246: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_246 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_123(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_247: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_247 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_insert_127(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_249: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_249 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_248,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_248).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_250: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_250 = vec![c; (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_operator_EqualEqual_16(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        == ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn basic_string_get_allocator_131(
    __return: *mut CxxAllocator<libc::c_char>,
    _a0: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    __return.write(CxxAllocator::zero_init());
    return;
}
pub unsafe fn char_traits_eq_90(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_copy_91(
    mut to: *mut libc::c_char,
    mut from: *const libc::c_char,
    mut n: usize,
) -> *mut libc::c_char {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            'for_body: {
                (*to.offset((i) as isize)) = *from.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub unsafe fn char_traits_copy_94(
    mut to: *mut i32,
    mut from: *const i32,
    mut n: usize,
) -> *mut i32 {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            'for_body: {
                (*to.offset((i) as isize)) = *from.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub unsafe fn char_traits_eof_87() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_eof_95() -> u32 {
    return -1_i32 as u32;
}
pub unsafe fn char_traits_to_int_type_89(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_int_type_93(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.as_ptr() as *const i32;
    {
        {
            return (*c) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_92(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_to_char_type_97(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.as_ptr() as *const u32;
    return (*c) as i32;
}
pub unsafe fn char_traits_eq_int_type_88(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_int_type_96(
    a: LvalueRef<Const<u32>>,
    b: LvalueRef<Const<u32>>,
) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_132(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = libc::c_char;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> libc::c_char {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    unsafe fn postfix_increment(
        __return: *mut std_istreambuf_iterator_char____proxy,
        a: LvalueRef<Self>,
    ) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type IndirectionResult = i32;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type PostfixIncrementResult = std_istreambuf_iterator_wchar_t____proxy;
    unsafe fn postfix_increment(
        __return: *mut std_istreambuf_iterator_wchar_t____proxy,
        a: LvalueRef<Self>,
    ) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<()> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__std_char_traits_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl Destructible for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const none_5);
    std::cell::LazyCell::force(&*&raw const ctype_6);
    std::cell::LazyCell::force(&*&raw const numeric_7);
    std::cell::LazyCell::force(&*&raw const collate_8);
    std::cell::LazyCell::force(&*&raw const time_9);
    std::cell::LazyCell::force(&*&raw const monetary_10);
    std::cell::LazyCell::force(&*&raw const messages_11);
    std::cell::LazyCell::force(&*&raw const all_12);
    std::cell::LazyCell::force(&*&raw const boolalpha_53);
    std::cell::LazyCell::force(&*&raw const dec_54);
    std::cell::LazyCell::force(&*&raw const fixed_55);
    std::cell::LazyCell::force(&*&raw const hex_56);
    std::cell::LazyCell::force(&*&raw const internal_57);
    std::cell::LazyCell::force(&*&raw const left_58);
    std::cell::LazyCell::force(&*&raw const oct_59);
    std::cell::LazyCell::force(&*&raw const right_60);
    std::cell::LazyCell::force(&*&raw const scientific_61);
    std::cell::LazyCell::force(&*&raw const showbase_62);
    std::cell::LazyCell::force(&*&raw const showpoint_63);
    std::cell::LazyCell::force(&*&raw const showpos_64);
    std::cell::LazyCell::force(&*&raw const skipws_65);
    std::cell::LazyCell::force(&*&raw const unitbuf_66);
    std::cell::LazyCell::force(&*&raw const uppercase_67);
    std::cell::LazyCell::force(&*&raw const adjustfield_68);
    std::cell::LazyCell::force(&*&raw const basefield_69);
    std::cell::LazyCell::force(&*&raw const floatfield_70);
    std::cell::LazyCell::force(&*&raw const badbit_71);
    std::cell::LazyCell::force(&*&raw const eofbit_72);
    std::cell::LazyCell::force(&*&raw const failbit_73);
    std::cell::LazyCell::force(&*&raw const goodbit_74);
    std::cell::LazyCell::force(&*&raw const app_75);
    std::cell::LazyCell::force(&*&raw const ate_76);
    std::cell::LazyCell::force(&*&raw const binary_77);
    std::cell::LazyCell::force(&*&raw const in_78);
    std::cell::LazyCell::force(&*&raw const out_79);
    std::cell::LazyCell::force(&*&raw const trunc_80);
    std::cell::LazyCell::force(&*&raw const __noreplace_81);
    std::cell::LazyCell::force(&*&raw const beg_82);
    std::cell::LazyCell::force(&*&raw const cur_83);
    std::cell::LazyCell::force(&*&raw const end_84);
    std::cell::LazyCell::force(&*&raw const upper_102);
    std::cell::LazyCell::force(&*&raw const lower_103);
    std::cell::LazyCell::force(&*&raw const alpha_104);
    std::cell::LazyCell::force(&*&raw const digit_105);
    std::cell::LazyCell::force(&*&raw const xdigit_106);
    std::cell::LazyCell::force(&*&raw const space_107);
    std::cell::LazyCell::force(&*&raw const print_108);
    std::cell::LazyCell::force(&*&raw const graph_109);
    std::cell::LazyCell::force(&*&raw const cntrl_110);
    std::cell::LazyCell::force(&*&raw const punct_111);
    std::cell::LazyCell::force(&*&raw const alnum_112);
    std::cell::LazyCell::force(&*&raw const blank_113);
    std::cell::LazyCell::force(&*&raw const table_size_114);
    std::cell::LazyCell::force(&*&raw const id_23);
    std::cell::LazyCell::force(&*&raw const id_27);
    std::cell::LazyCell::force(&*&raw const id_25);
    std::cell::LazyCell::force(&*&raw const id_29);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_247);
    std::cell::LazyCell::force(&*&raw const cout_249);
}
