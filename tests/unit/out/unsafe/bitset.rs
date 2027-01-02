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
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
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
pub unsafe fn __cpp2rust_locale_lock_1() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_2)));
}
pub static mut none_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_10: std::cell::LazyCell<i32> =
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
                (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_11)).prefix_inc();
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
        let global: *const std_locale = (__cpp2rust_global_locale_12()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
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
            temporary!(__tmp_0: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_0,
                    std_locale::constructor_3(&raw mut __tmp_0, name)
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
pub unsafe fn __cpp2rust_is_classic_13(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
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
            && (basic_string_operator_EqualEqual_14(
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
                (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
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
                    (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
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
                (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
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
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                        ) {
                            (__tmp_1, __tmp_2) => {
                                (*__tmp_1) = (*__tmp_2).clone();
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
                        let mut __tmp_3 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_15))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_3, libc::strlen(__tmp_3)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_16))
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
                temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_4 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_4),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_5 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_5),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                                temporary!(
                                    __tmp_8,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_8).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_8,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_17,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_8).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_6, __tmp_7) => {
                                    (*__tmp_6) = std::mem::replace(&mut (*__tmp_7), vec![0]);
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
                            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_9 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_10 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_17,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_10,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_10).add(i) != 0)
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
                                temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                    temporary!(
                                        __tmp_13 = {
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
                                ) {
                                    (__tmp_11, __tmp_12) => {
                                        (*__tmp_11) = std::mem::replace(&mut (*__tmp_12), vec![0]);
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match (
                &mut *((*impl_).names).element(6_usize) as *mut Vec<libc::c_char>,
                &mut *((*impl_).names).element(0_usize) as *const Vec<libc::c_char>,
            ) {
                (__tmp_14, __tmp_15) => {
                    (*__tmp_14) = (*__tmp_15).clone();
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
                if __cpp2rust_is_classic_13(LvalueRef::bind(it)) {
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
                    temporary!(__tmp_16: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_16,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_16,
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
        std::cell::LazyCell::force(&*&raw const classic_18);
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_18)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_12() -> LvalueRef<std_locale> {
    std::cell::LazyCell::force(&*&raw const global_19);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_19)),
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
        let global: *mut std_locale = (__cpp2rust_global_locale_12()).as_ptr() as *mut std_locale;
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
                    (__cpp2rust_locale_lock_1()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_17,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_17,)
            )) != {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        } {
            {
                temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_18,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_18,)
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
        if __cpp2rust_is_classic_13(LvalueRef::bind(name)) {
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
pub unsafe fn __cpp2rust_find_facet_20(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_21))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_21))),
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
pub unsafe fn use_facet_22(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_20(LvalueRef::bind(loc));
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
static mut locked_2: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_11: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_15: std::cell::LazyCell<[*const libc::c_char; 12]> =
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
static mut order_16: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_17: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut classic_18: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_18),
            ))
        });
        __static
    }
});
static mut global_19: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_19),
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
            LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_23()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_19: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_19 = make_error_code_24(e,)))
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
            LvalueRef::bind((system_category_25()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_25()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_26(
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
            temporary!(__tmp_20: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_20 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_26(LvalueRef::bind(&mut __tmp_20), LvalueRef::bind(condition))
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
            let mut __tmp_21 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_21,
                (0..).take_while(|&i| *(__tmp_21).add(i) != 0).count() + 1,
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
            let mut __tmp_22 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_22,
                (0..).take_while(|&i| *(__tmp_22).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_23() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_27);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_27)).__base);
}
pub unsafe fn system_category_25() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_28);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_28)).__base);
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
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_23,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_23,)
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
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_24 = {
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
                                __tmp_25,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_25,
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
            temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_26 = std::slice::from_raw_parts(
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
            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_27 = std::slice::from_raw_parts(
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
static mut category_27: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_27),
                ))
            });
            __static
        }
    });
static mut category_28: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_28),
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
pub unsafe fn operator_bitand_29(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_30(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_31(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_32(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_30(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_29, __tmp_28) => {
                __tmp_28.write(__tmp_29);
                __tmp_28
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_33(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_29(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_31, __tmp_30) => {
                __tmp_30.write(__tmp_31);
                __tmp_30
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
pub unsafe fn operator_bitor_34(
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
pub unsafe fn operator_bitand_35(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_36(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_37(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_36(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_33, __tmp_32) => {
                __tmp_32.write(__tmp_33);
                __tmp_32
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
            let mut __tmp_34 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_34,
                (0..).take_while(|&i| *(__tmp_34).add(i) != 0).count() + 1,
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
pub unsafe fn iostream_category_38() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_39);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_39)).__base);
}
pub unsafe fn make_error_code_24(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_38()).as_ptr() as *const std_error_category),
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
pub static mut boolalpha_40: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_41: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_42: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_43: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_44: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_45: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_46: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_47: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_48: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_49: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_50: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_51: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_52: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_53: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_54: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_55: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_30(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_30(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_56: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_30(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_30(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_57: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_30(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_58: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_59: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_60: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_61: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_62: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_63: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_64: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_65: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_66: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_67: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_68: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_69: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_70: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_71: std::cell::LazyCell<std__Ios_Seekdir> =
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
            operator_bitor_assign_32(LvalueRef::bind(_a), flags)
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
                operator_bitand_29(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_31(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_29(_a, mask)
            };
            operator_bitor_30(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_33(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_31(_a)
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
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_72);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_72)) = sync;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_73)).postfix_inc();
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
            operator_bitor_30(_a, 2 as std__Ios_Fmtflags)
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
                operator_bitor_assign_37(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_35(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_35: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_35,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_35,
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
static mut category_39: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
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
static mut synced_72: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_74(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_74(LvalueRef::bind(&c)) as i32,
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
                char_traits_copy_75(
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
                temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_36 = char_traits_eof_76() as i32);
                    char_traits_eq_int_type_77(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_36))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_78(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_76() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_37 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_38 = char_traits_eof_76() as i32);
                char_traits_eq_int_type_77(
                    LvalueRef::bind(&mut __tmp_37),
                    LvalueRef::bind(&mut __tmp_38),
                )
            }
        } {
            return char_traits_eof_76() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_74(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_76() as i32;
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
                char_traits_copy_75(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_39 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_74(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_40 = char_traits_eof_76() as i32);
                    char_traits_eq_int_type_77(
                        LvalueRef::bind(&mut __tmp_39),
                        LvalueRef::bind(&mut __tmp_40),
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
        return char_traits_eof_76() as i32;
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
pub static mut upper_79: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_80: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_81: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_82: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_83: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_84: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_85: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_86: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_87: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_88: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_89: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_90: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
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
pub static mut table_size_91: std::cell::LazyCell<usize> =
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
        std::cell::LazyCell::force(&*&raw const table_92);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_92))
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
pub static mut id_21: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
            temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_41 = std::slice::from_raw_parts(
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
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_13(LvalueRef::bind(name)));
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
            let mut __tmp_42 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_42)) {
                ((__tmp_42) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_42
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
static mut table_92: std::cell::LazyCell<std___cpp2rust_ctype_table> =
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
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_36(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_35(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_43: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_43 = make_error_code_24(std_io_errc_stream,)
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
                operator_bitor_36(_a, state)
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_35(_a, 1 as std__Ios_Iostate)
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
                &raw const (*((use_facet_22(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_37(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_35(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_37(LvalueRef::bind(_a), state)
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
            operator_bitor_30(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_61)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_58)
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
            operator_bitand_29(_a, 8192 as std__Ios_Fmtflags)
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
                    operator_bitand_29(_a, 176 as std__Ios_Fmtflags)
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
                    temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_44 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_45 = char_traits_eof_76() as i32);
                        char_traits_eq_int_type_77(
                            LvalueRef::bind(&mut __tmp_44),
                            LvalueRef::bind(&mut __tmp_45),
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
pub unsafe fn operator_shl_93(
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
pub unsafe fn operator_shl_94(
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
impl std_bitset_10_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        str: LvalueRef<Const<Vec<libc::c_char>>>,
        mut pos: usize,
        mut n: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let str = str.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).words_).write([0_u64]);
        if (pos) > ((*str).len() - 1) {
            std::process::abort();
        }
        let mut rest: usize = ((*str).len() - 1).wrapping_sub(pos);
        std_bitset_10_::__set_40_char_struct_std_char_traits_char_(
            LvalueRef::bind(this),
            (*str).as_ptr().offset((pos) as isize),
            if (n) < (rest) { n } else { rest },
            zero,
            one,
        );
    }
}
impl std_bitset_10_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut str: *const libc::c_char,
        mut n: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        (&raw mut (*this).words_).write([0_u64]);
        if (str).is_null() {
            std::process::abort();
        }
        let mut size: usize = n;
        if (n) == (usize::MAX) {
            size = char_traits_length_95(str) as usize;
        }
        std_bitset_10_::__set_40_char_struct_std_char_traits_char_(
            LvalueRef::bind(this),
            str,
            size,
            zero,
            one,
        );
    }
}
static mut kWords_96: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (10_u64) == (0_u64) {
        1_u64
    } else {
        (((10_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_10__reference {
    set_: *mut std_bitset_10_,
    pos_: usize,
}
impl std_bitset_10__reference {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_ptr() as *mut std_bitset_10__reference;
        {
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__assign(LvalueRef::bind(&raw mut (*(*this).set_)), _pos, value)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bitset_10__reference;
        return {
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__get(
                LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                _pos,
            )
        };
    }
    pub unsafe fn flip(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_ptr() as *mut std_bitset_10__reference;
        {
            let __object = &raw mut (*(*this).set_);
            let _pos: usize = (*this).pos_;
            let _value: bool = !({
                let _pos: usize = (*this).pos_;
                std_bitset_10_::__get(
                    LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                    _pos,
                )
            });
            std_bitset_10_::__assign(LvalueRef::bind(__object), _pos, _value)
        };
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self, mut set: *mut std_bitset_10_, mut pos: usize) {
        (&raw mut (*this).set_).write(set);
        (&raw mut (*this).pos_).write(pos);
    }
}
impl CopyAssignable for std_bitset_10__reference {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10__reference>>,
    ) -> LvalueRef<std_bitset_10__reference> {
        let this = this.as_ptr() as *mut std_bitset_10__reference;
        let other = other.as_ptr() as *const std_bitset_10__reference;
        {
            let __object = &raw mut (*(*this).set_);
            let _pos: usize = (*this).pos_;
            std_bitset_10_::__assign(
                LvalueRef::bind(__object),
                _pos,
                std_bitset_10__reference::to_bool(LvalueRef::bind(&raw const (*other))),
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
pub struct std_bitset_10_ {
    words_: [u64; 1],
}
impl std_bitset_10_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([if (10_u64) < (64_u64) {
            (value)
                & ((((1_u64) << ((10_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64))
        } else {
            value
        }]);
    }
    pub unsafe fn operator_bitor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        let other = other.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] |= (*other).words_[i];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_bitxor_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        let other = other.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] ^= (*other).words_[i];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        if (n) >= (10_u64 as usize) {
            return LvalueRef::bind(
                (std_bitset_10_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_10_
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 1 as usize;
            'loop_: while (i.postfix_dec()) > (0_usize) {
                let mut word: u64 = if (i) >= (words) {
                    ((*this).words_[(i).wrapping_sub(words)]) << (bits)
                } else {
                    0_u64
                };
                if ((bits) != (0_usize)) && ((i) > (words)) {
                    word |= ((*this).words_[((i).wrapping_sub(words)).wrapping_sub(1_usize)])
                        >> ((64_usize).wrapping_sub(bits));
                }
                (*this).words_[i] = word;
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        if (n) >= (10_u64 as usize) {
            return LvalueRef::bind(
                (std_bitset_10_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_10_
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    let mut word: u64 = if ((i).wrapping_add(words)) < (1 as usize) {
                        ((*this).words_[(i).wrapping_add(words)]) >> (bits)
                    } else {
                        0_u64
                    };
                    if ((bits) != (0_usize))
                        && ((((i).wrapping_add(words)).wrapping_add(1_usize)) < (1 as usize))
                    {
                        word |= ((*this).words_[((i).wrapping_add(words)).wrapping_add(1_usize)])
                            << ((64_usize).wrapping_sub(bits));
                    }
                    (*this).words_[i] = word;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = this.as_ptr() as *const std_bitset_10_;
        let mut result: std_bitset_10_ = *this;
        std_bitset_10_::operator_shl_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_10_ {
        let this = this.as_ptr() as *const std_bitset_10_;
        let mut result: std_bitset_10_ = *this;
        std_bitset_10_::operator_shr_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_10_ {
        let this = this.as_ptr() as *const std_bitset_10_;
        let mut result: std_bitset_10_ = *this;
        std_bitset_10_::flip_17(LvalueRef::bind(&raw mut result));
        return result;
    }
    pub unsafe fn set_13(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] = !0_u64;
                }
                i.prefix_inc();
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] = 0_u64;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_16(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        std_bitset_10_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::reset: __position (which is ".as_ptr(),
        );
        std_bitset_10_::__assign(LvalueRef::bind(this), pos, false);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    (*this).words_[i] = !(*this).words_[i];
                }
                i.prefix_inc();
            }
        }
        std_bitset_10_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_18(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<std_bitset_10_> {
        let this = this.as_ptr() as *mut std_bitset_10_;
        std_bitset_10_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::flip: __position (which is ".as_ptr(),
        );
        {
            let __object = this;
            let _pos: usize = pos;
            let _value: bool = !(std_bitset_10_::__get(LvalueRef::bind((this).cast_const()), pos));
            std_bitset_10_::__assign(LvalueRef::bind(__object), _pos, _value)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        return std_bitset_10_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn operator_index_20(
        this: LvalueRef<Self>,
        mut pos: usize,
    ) -> std_bitset_10__reference {
        let this = this.as_ptr() as *mut std_bitset_10_;
        return {
            let mut __v: std_bitset_10__reference = ZeroInitialization::zero_init();
            std_bitset_10__reference::constructor_2(&raw mut __v, this, pos);
            __v
        };
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_bitset_10_;
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    count =
                        (count).wrapping_add((((*this).words_[i]).count_ones() as i32) as usize);
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_bitset_10_;
        return 10_u64 as usize;
    }
    pub unsafe fn any(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != (0_u64) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        return !(std_bitset_10_::any(LvalueRef::bind(this)));
    }
    pub unsafe fn all(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        return (std_bitset_10_::count(LvalueRef::bind(this))) == (10_u64 as usize);
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        let other = other.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != ((*other).words_[i]) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_10_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        let other = other.as_ptr() as *const std_bitset_10_;
        return !(std_bitset_10_::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(other),
        ));
    }
    pub unsafe fn to_ullong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != (0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_bitset_10_;
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != (0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_10_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_ptr() as *mut std_bitset_10_;
        let mut mask: u64 = (1_u64) << ((pos).wrapping_rem(64_usize));
        if value {
            (*this).words_[(pos).wrapping_div(64_usize)] |= mask;
        } else {
            (*this).words_[(pos).wrapping_div(64_usize)] &= !mask;
        }
    }
    unsafe fn __trim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_bitset_10_;
        {
            (*this).words_[(1 as usize).wrapping_sub(1_usize)] &=
                (((1_u64) << ((10_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64);
        }
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr() as *const std_bitset_10_;
        if (pos) >= (10_u64 as usize) {
            let mut message: Vec<libc::c_char> = std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec();
            let _dtor_message = DestroyGuard::new(&raw mut message);
            {
                temporary!(__tmp_46: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_46 =
                                u64::format_into(pos as u64, &mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(
                    c") >= _Nb (which is ".as_ptr(),
                    libc::strlen(c") >= _Nb (which is ".as_ptr()),
                )
                .to_vec();
                (message).append_chars(&__s);
            };
            {
                temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_47 = u64::format_into(10_u64, &mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(c")".as_ptr(), libc::strlen(c")".as_ptr()))
                    .to_vec();
                (message).append_chars(&__s);
            };
            {
                let mut __tmp_48 = { (message).as_ptr() };
                std::process::abort()
            };
        }
    }
    pub unsafe fn to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_bitset_10_;
        let mut str: Vec<libc::c_char> = vec![zero; (10_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (10_u64 as usize) {
                'for_body: {
                    if std_bitset_10_::__get(LvalueRef::bind(this), i) {
                        str[(((10_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut str, vec![0]));
        return;
    }
    unsafe fn __set_40_char_struct_std_char_traits_char_(
        this: LvalueRef<Self>,
        mut str: *const libc::c_char,
        mut size: usize,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_bitset_10_;
        let mut used: usize = if (size) < (10_u64 as usize) {
            size as u64
        } else {
            10_u64
        } as usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (used) {
                'for_body: {
                    if char_traits_eq_97(
                        LvalueRef::bind(&(*str.offset((i) as isize))),
                        LvalueRef::bind(&one),
                    ) {
                        std_bitset_10_::__assign(
                            LvalueRef::bind(this),
                            ((used).wrapping_sub(1_usize)).wrapping_sub(i),
                            true,
                        );
                    } else if !(char_traits_eq_97(
                        LvalueRef::bind(&(*str.offset((i) as isize))),
                        LvalueRef::bind(&zero),
                    )) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
impl Default for std_bitset_10_ {
    fn default() -> Self {
        unsafe { std_bitset_10_ { words_: [0_u64] } }
    }
}
static mut kWords_98: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (70_u64) == (0_u64) {
        1_u64
    } else {
        (((70_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_70__reference {
    set_: *mut std_bitset_70_,
    pos_: usize,
}
impl std_bitset_70__reference {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_bitset_70__reference;
        return {
            let _pos: usize = (*this).pos_;
            std_bitset_70_::__get(
                LvalueRef::bind(&raw const (*((*this).set_).cast_const())),
                _pos,
            )
        };
    }
    unsafe fn constructor_2(this: *mut Self, mut set: *mut std_bitset_70_, mut pos: usize) {
        (&raw mut (*this).set_).write(set);
        (&raw mut (*this).pos_).write(pos);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_70_ {
    words_: [u64; 2],
}
impl std_bitset_70_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([
            if (70_u64) < (64_u64) {
                (value)
                    & ((((1_u64) << ((70_u64 as u64).wrapping_rem(64_u64))) as u64)
                        .wrapping_sub(1_u64))
            } else {
                value
            },
            0_u64,
        ]);
    }
    pub unsafe fn operator_bitand_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        let other = other.as_ptr() as *const std_bitset_70_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    (*this).words_[i] &= (*other).words_[i];
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        if (n) >= (70_u64 as usize) {
            return LvalueRef::bind(
                (std_bitset_70_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_70_
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 2 as usize;
            'loop_: while (i.postfix_dec()) > (0_usize) {
                let mut word: u64 = if (i) >= (words) {
                    ((*this).words_[(i).wrapping_sub(words)]) << (bits)
                } else {
                    0_u64
                };
                if ((bits) != (0_usize)) && ((i) > (words)) {
                    word |= ((*this).words_[((i).wrapping_sub(words)).wrapping_sub(1_usize)])
                        >> ((64_usize).wrapping_sub(bits));
                }
                (*this).words_[i] = word;
            }
        }
        std_bitset_70_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr_assign(
        this: LvalueRef<Self>,
        mut n: usize,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        if (n) >= (70_u64 as usize) {
            return LvalueRef::bind(
                (std_bitset_70_::reset_15(LvalueRef::bind(this))).as_ptr() as *mut std_bitset_70_
            );
        }
        let mut words: usize = (n).wrapping_div(64_usize);
        let mut bits: usize = (n).wrapping_rem(64_usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    let mut word: u64 = if ((i).wrapping_add(words)) < (2 as usize) {
                        ((*this).words_[(i).wrapping_add(words)]) >> (bits)
                    } else {
                        0_u64
                    };
                    if ((bits) != (0_usize))
                        && ((((i).wrapping_add(words)).wrapping_add(1_usize)) < (2 as usize))
                    {
                        word |= ((*this).words_[((i).wrapping_add(words)).wrapping_add(1_usize)])
                            << ((64_usize).wrapping_sub(bits));
                    }
                    (*this).words_[i] = word;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shr(this: LvalueRef<Const<Self>>, mut n: usize) -> std_bitset_70_ {
        let this = this.as_ptr() as *const std_bitset_70_;
        let mut result: std_bitset_70_ = *this;
        std_bitset_70_::operator_shr_assign(LvalueRef::bind(&raw mut result), n);
        return result;
    }
    pub unsafe fn operator_bitnot(this: LvalueRef<Const<Self>>) -> std_bitset_70_ {
        let this = this.as_ptr() as *const std_bitset_70_;
        let mut result: std_bitset_70_ = *this;
        std_bitset_70_::flip_17(LvalueRef::bind(&raw mut result));
        return result;
    }
    pub unsafe fn set_14(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut value: bool,
    ) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        std_bitset_70_::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"bitset::set: __position (which is ".as_ptr(),
        );
        std_bitset_70_::__assign(LvalueRef::bind(this), pos, value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset_15(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    (*this).words_[i] = 0_u64;
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn flip_17(this: LvalueRef<Self>) -> LvalueRef<std_bitset_70_> {
        let this = this.as_ptr() as *mut std_bitset_70_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    (*this).words_[i] = !(*this).words_[i];
                }
                i.prefix_inc();
            }
        }
        std_bitset_70_::__trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_index_20(
        this: LvalueRef<Self>,
        mut pos: usize,
    ) -> std_bitset_70__reference {
        let this = this.as_ptr() as *mut std_bitset_70_;
        return {
            let mut __v: std_bitset_70__reference = ZeroInitialization::zero_init();
            std_bitset_70__reference::constructor_2(&raw mut __v, this, pos);
            __v
        };
    }
    pub unsafe fn test(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_70_;
        std_bitset_70_::__check(
            LvalueRef::bind(this),
            pos,
            c"bitset::test: __position (which is ".as_ptr(),
        );
        return std_bitset_70_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_bitset_70_;
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    count =
                        (count).wrapping_add((((*this).words_[i]).count_ones() as i32) as usize);
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_bitset_70_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_bitset_70_;
        let other = other.as_ptr() as *const std_bitset_70_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (2 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != ((*other).words_[i]) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_70_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_ptr() as *mut std_bitset_70_;
        let mut mask: u64 = (1_u64) << ((pos).wrapping_rem(64_usize));
        if value {
            (*this).words_[(pos).wrapping_div(64_usize)] |= mask;
        } else {
            (*this).words_[(pos).wrapping_div(64_usize)] &= !mask;
        }
    }
    unsafe fn __trim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_bitset_70_;
        {
            (*this).words_[(2 as usize).wrapping_sub(1_usize)] &=
                (((1_u64) << ((70_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64);
        }
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr() as *const std_bitset_70_;
        if (pos) >= (70_u64 as usize) {
            let mut message: Vec<libc::c_char> = std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec();
            let _dtor_message = DestroyGuard::new(&raw mut message);
            {
                temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_49 =
                                u64::format_into(pos as u64, &mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(
                    c") >= _Nb (which is ".as_ptr(),
                    libc::strlen(c") >= _Nb (which is ".as_ptr()),
                )
                .to_vec();
                (message).append_chars(&__s);
            };
            {
                temporary!(__tmp_50: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (message).append_chars(
                        (*temporary!(
                            __tmp_50 = u64::format_into(70_u64, &mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))
                        .chars(),
                    );
                }
            };
            {
                let __s = ::std::slice::from_raw_parts(c")".as_ptr(), libc::strlen(c")".as_ptr()))
                    .to_vec();
                (message).append_chars(&__s);
            };
            {
                let mut __tmp_51 = { (message).as_ptr() };
                std::process::abort()
            };
        }
    }
    pub unsafe fn to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_bitset_70_;
        let mut str: Vec<libc::c_char> = vec![zero; (70_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (70_u64 as usize) {
                'for_body: {
                    if std_bitset_70_::__get(LvalueRef::bind(this), i) {
                        str[(((70_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut str, vec![0]));
        return;
    }
}
impl Default for std_bitset_70_ {
    fn default() -> Self {
        unsafe { std_bitset_70_ { words_: [0_u64; 2] } }
    }
}
static mut kWords_99: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (8_u64) == (0_u64) {
        1_u64
    } else {
        (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_8__reference {
    set_: *mut std_bitset_8_,
    pos_: usize,
}
impl std_bitset_8__reference {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_8_ {
    words_: [u64; 1],
}
impl std_bitset_8_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([if (8_u64) < (64_u64) {
            (value)
                & ((((1_u64) << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64))
        } else {
            value
        }]);
    }
    pub unsafe fn operator_index_19(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_8_;
        return std_bitset_8_::__get(LvalueRef::bind(this), pos);
    }
    pub unsafe fn to_ulong(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_bitset_8_;
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    if ((*this).words_[i]) != (0_u64) {
                        std::process::abort();
                    }
                }
                i.prefix_inc();
            }
        }
        return (*this).words_[(0) as usize];
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_8_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
}
pub unsafe fn operator_bitor_100(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = a.as_ptr() as *const std_bitset_10_;
    let b = b.as_ptr() as *const std_bitset_10_;
    let mut result: std_bitset_10_ = *a;
    std_bitset_10_::operator_bitor_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_bitxor_101(
    a: LvalueRef<Const<std_bitset_10_>>,
    b: LvalueRef<Const<std_bitset_10_>>,
) -> std_bitset_10_ {
    let a = a.as_ptr() as *const std_bitset_10_;
    let b = b.as_ptr() as *const std_bitset_10_;
    let mut result: std_bitset_10_ = *a;
    std_bitset_10_::operator_bitxor_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_shl_102(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    set: LvalueRef<Const<std_bitset_10_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let set = set.as_ptr() as *const std_bitset_10_;
    let facet: *const std_ctype_char_ = {
        temporary!(__tmp_52: std_locale = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_52,
                std_ios_base::getloc(
                    LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base),
                    &raw mut __tmp_52,
                )
            );
            use_facet_22(LvalueRef::bind(&mut __tmp_52))
        })
        .as_ptr() as *const std_ctype_char_
    };
    return LvalueRef::bind({
        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
        & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = os ; temporary!(__tmp_53,   { let __object = &raw const ( * set ) ; let _zero: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '0' as libc::c_char   , ) ; let _one: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '1' as libc::c_char   , ) ; std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(__object) , &raw mut __tmp_53 , _zero , _one , ) }   ); operator_shl_94 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_53 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
    });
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
pub static mut __cpp2rust_cout_buffer_103: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_103),
            ))
        });
        __static
    }
});
pub static mut cout_105: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_103,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_105),
                ))
            });
            __static
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: std_bitset_10_ = <std_bitset_10_>::default();
    object!(b, std_bitset_10_::constructor_2(5_u64));
    object!(
        c,
        std_bitset_10_::constructor_4_2(
            c"1100101".as_ptr(),
            usize::MAX,
            '0' as libc::c_char,
            '1' as libc::c_char
        )
    );
    object!(d, std_bitset_10_, |d| {
        temporary!(__tmp_54: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_bitset_10_::constructor_3_1(
            d,
            LvalueRef::bind(temporary!(
                __tmp_54 = std::slice::from_raw_parts(
                    c"0011".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"0011".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            0_usize,
            usize::MAX,
            '0' as libc::c_char,
            '1' as libc::c_char,
        )
    });
    let mut big: std_bitset_70_ = <std_bitset_70_>::default();
    std_bitset_70_::set_14(
        LvalueRef::bind(
            &raw mut (*((std_bitset_70_::set_14(LvalueRef::bind(&raw mut big), 69_usize, true))
                .as_ptr() as *mut std_bitset_70_)),
        ),
        3_usize,
        true,
    );
    std_bitset_10_::set_13(LvalueRef::bind(&raw mut a));
    std_bitset_10_::reset_16(LvalueRef::bind(&raw mut a), 2_usize);
    std_bitset_10_::flip_18(LvalueRef::bind(&raw mut a), 0_usize);
    {
        temporary!(__tmp_55: std_bitset_10__reference = ZeroInitialization::zero_init());
        std_bitset_10__reference::operator_assign_1(
            LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_55 =
                        std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 5_usize,)
                ))),
            ),
            false,
        )
    };
    {
        temporary!(__tmp_56: std_bitset_10__reference = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std_bitset_10__reference = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_56 = std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 2_usize,)
            );
            assign!(
                (*(temporary!(
                    __tmp_57 =
                        std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 4_usize,)
                ))) = __tmp_56
            )
        }
    };
    {
        temporary!(__tmp_58: std_bitset_10__reference = ZeroInitialization::zero_init());
        std_bitset_10__reference::flip(LvalueRef::bind(
            &mut (*(temporary!(
                __tmp_58 = std_bitset_10_::operator_index_20(LvalueRef::bind(&raw mut a), 1_usize,)
            ))),
        ))
    };
    {
        temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %s %s\n" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_59, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_59 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   ,   ( *temporary!(__tmp_60, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(&raw const b ) , &raw mut __tmp_60 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   ,   ( *temporary!(__tmp_61, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_62 =     { let _a: *const std_bitset_10_  = & b ; operator_bitor_100 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & c ) , ) }     ) ) ) ) , &raw mut __tmp_61 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   , )
    };
    libc::printf(
        c"%zu %zu %d %d %d\n".as_ptr() as *const libc::c_char,
        std_bitset_10_::count(LvalueRef::bind(&raw const a)),
        std_bitset_10_::size(LvalueRef::bind(&raw const a)),
        std_bitset_10_::any(LvalueRef::bind(&raw const a)) as i32,
        std_bitset_10_::none(LvalueRef::bind(&raw const a)) as i32,
        std_bitset_10_::all(LvalueRef::bind(&raw const a)) as i32,
    );
    {
        temporary!(__tmp_63: std_bitset_10_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%lu %llu\n".as_ptr() as *const libc::c_char,
            std_bitset_10_::to_ulong(LvalueRef::bind(&raw const c)),
            std_bitset_10_::to_ullong(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_63 = {
                        let _a: *const std_bitset_10_ = &c;
                        operator_bitxor_101(LvalueRef::bind(_a), LvalueRef::bind(&b))
                    }
                ))),
            )),
        )
    };
    {
        temporary!(__tmp_65: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: std_bitset_10_ = ZeroInitialization::zero_init());
        temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %s %s\n" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_64, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_65 =   std_bitset_10_ :: operator_shl ( LvalueRef::bind(&raw const c ) , 2_usize , )   ) ) ) ) , &raw mut __tmp_64 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   ,   ( *temporary!(__tmp_66, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_67 =   std_bitset_10_ :: operator_shr ( LvalueRef::bind(&raw const c ) , 2_usize , )   ) ) ) ) , &raw mut __tmp_66 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   ,   ( *temporary!(__tmp_68, std_bitset_10_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_69 =   std_bitset_10_ :: operator_bitnot ( LvalueRef::bind(&raw const c ) , )   ) ) ) ) , &raw mut __tmp_68 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   , )
    };
    {
        temporary!(__tmp_71: std_bitset_70_ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_bitset_70__reference = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %zu %d %d\n" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_70, std_bitset_70_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_71 =   std_bitset_70_ :: operator_shr ( LvalueRef::bind(&raw const big ) , 65_usize , )   ) ) ) ) , &raw mut __tmp_70 ,   '0' as libc::c_char   ,   '1' as libc::c_char   , ) )   ).as_ptr()   ,   std_bitset_70_::count ( LvalueRef::bind(&raw const big ) , )   ,     std_bitset_70__reference::to_bool ( LvalueRef::bind(& ( * (temporary!(__tmp_72 = std_bitset_70_ :: operator_index_20 ( LvalueRef::bind(&raw mut big ) , 69_usize , ) ) ) ) ) , ) as i32     ,     std_bitset_70_::test ( LvalueRef::bind(&raw const big ) , 4_usize , ) as i32     , )
    };
    std_bitset_70_::operator_shl_assign(LvalueRef::bind(&raw mut big), 1_usize);
    {
        temporary!(__tmp_74: std_bitset_70_ = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std_bitset_70_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_73 = std_bitset_70_::operator_bitnot(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_74,
                        std_bitset_70_::constructor_2(&raw mut __tmp_74, 16_u64)
                    )))
                ),)
            );
            std_bitset_70_::operator_bitand_assign(
                LvalueRef::bind(&raw mut big),
                LvalueRef::bind(&mut __tmp_73),
            )
        }
    };
    {
        temporary!(__tmp_75: std_bitset_70_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            std_bitset_70_::count(LvalueRef::bind(&raw const big)),
            ({
                let __object = &raw const big;
                temporary!(__tmp_75 = <std_bitset_70_>::default());
                std_bitset_70_::operator_eq(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_75),
                )
            }) as i32,
        )
    };
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_105));
                    operator_shl_102(LvalueRef::bind(_os), LvalueRef::bind(&b))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_93(LvalueRef::bind(_out), ' ' as libc::c_char)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_102(LvalueRef::bind(_os), LvalueRef::bind(&d))
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_93(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    let k: std_bitset_10_ = c;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        std_bitset_10_::operator_index_19(LvalueRef::bind(&raw const k), 0_usize) as i32,
        std_bitset_10_::operator_ne(LvalueRef::bind(&raw const k), LvalueRef::bind(&c)) as i32,
    );
    object!(ce, std_bitset_8_::constructor_2(3_u64));
    const _: () = assert!(true, "ce[0]");;
    libc::printf(
        c"%lu\n".as_ptr() as *const libc::c_char,
        std_bitset_8_::to_ulong(LvalueRef::bind(&raw const ce)),
    );
    0
}
pub unsafe fn allocator_allocate_106(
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
pub unsafe fn allocator_allocate_107(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_108(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_109(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_110(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_111(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_112(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_113(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_114(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_115(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_116(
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
pub unsafe fn allocator_construct_117(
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
pub unsafe fn allocator_construct_118(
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
pub unsafe fn allocator_construct_119(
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
pub unsafe fn allocator_construct_120(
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
pub unsafe fn allocator_construct_121(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_122(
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
pub unsafe fn allocator_construct_123(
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
pub unsafe fn allocator_construct_124(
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
pub unsafe fn allocator_destroy_125(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
}
pub unsafe fn allocator_destroy_126(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_127(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_128(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_129(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_130(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_131(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_operator_EqualEqual_14(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        == ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn char_traits_eq_97(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_length_95(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_75(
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
pub unsafe fn char_traits_eof_76() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_to_int_type_74(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_78(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_eq_int_type_77(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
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
impl CopyAssignable for std_bitset_70__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_70__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_bitset_8__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const none_3);
    std::cell::LazyCell::force(&*&raw const ctype_4);
    std::cell::LazyCell::force(&*&raw const numeric_5);
    std::cell::LazyCell::force(&*&raw const collate_6);
    std::cell::LazyCell::force(&*&raw const time_7);
    std::cell::LazyCell::force(&*&raw const monetary_8);
    std::cell::LazyCell::force(&*&raw const messages_9);
    std::cell::LazyCell::force(&*&raw const all_10);
    std::cell::LazyCell::force(&*&raw const boolalpha_40);
    std::cell::LazyCell::force(&*&raw const dec_41);
    std::cell::LazyCell::force(&*&raw const fixed_42);
    std::cell::LazyCell::force(&*&raw const hex_43);
    std::cell::LazyCell::force(&*&raw const internal_44);
    std::cell::LazyCell::force(&*&raw const left_45);
    std::cell::LazyCell::force(&*&raw const oct_46);
    std::cell::LazyCell::force(&*&raw const right_47);
    std::cell::LazyCell::force(&*&raw const scientific_48);
    std::cell::LazyCell::force(&*&raw const showbase_49);
    std::cell::LazyCell::force(&*&raw const showpoint_50);
    std::cell::LazyCell::force(&*&raw const showpos_51);
    std::cell::LazyCell::force(&*&raw const skipws_52);
    std::cell::LazyCell::force(&*&raw const unitbuf_53);
    std::cell::LazyCell::force(&*&raw const uppercase_54);
    std::cell::LazyCell::force(&*&raw const adjustfield_55);
    std::cell::LazyCell::force(&*&raw const basefield_56);
    std::cell::LazyCell::force(&*&raw const floatfield_57);
    std::cell::LazyCell::force(&*&raw const badbit_58);
    std::cell::LazyCell::force(&*&raw const eofbit_59);
    std::cell::LazyCell::force(&*&raw const failbit_60);
    std::cell::LazyCell::force(&*&raw const goodbit_61);
    std::cell::LazyCell::force(&*&raw const app_62);
    std::cell::LazyCell::force(&*&raw const ate_63);
    std::cell::LazyCell::force(&*&raw const binary_64);
    std::cell::LazyCell::force(&*&raw const in_65);
    std::cell::LazyCell::force(&*&raw const out_66);
    std::cell::LazyCell::force(&*&raw const trunc_67);
    std::cell::LazyCell::force(&*&raw const __noreplace_68);
    std::cell::LazyCell::force(&*&raw const beg_69);
    std::cell::LazyCell::force(&*&raw const cur_70);
    std::cell::LazyCell::force(&*&raw const end_71);
    std::cell::LazyCell::force(&*&raw const upper_79);
    std::cell::LazyCell::force(&*&raw const lower_80);
    std::cell::LazyCell::force(&*&raw const alpha_81);
    std::cell::LazyCell::force(&*&raw const digit_82);
    std::cell::LazyCell::force(&*&raw const xdigit_83);
    std::cell::LazyCell::force(&*&raw const space_84);
    std::cell::LazyCell::force(&*&raw const print_85);
    std::cell::LazyCell::force(&*&raw const graph_86);
    std::cell::LazyCell::force(&*&raw const cntrl_87);
    std::cell::LazyCell::force(&*&raw const punct_88);
    std::cell::LazyCell::force(&*&raw const alnum_89);
    std::cell::LazyCell::force(&*&raw const blank_90);
    std::cell::LazyCell::force(&*&raw const table_size_91);
    std::cell::LazyCell::force(&*&raw const id_21);
    std::cell::LazyCell::force(&*&raw const kWords_96);
    std::cell::LazyCell::force(&*&raw const kWords_98);
    std::cell::LazyCell::force(&*&raw const kWords_99);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_103);
    std::cell::LazyCell::force(&*&raw const cout_105);
}
