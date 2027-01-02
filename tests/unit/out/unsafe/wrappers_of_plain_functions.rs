#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(
    f: RvalueRef<std_reference_wrapper_int__int__>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut std_reference_wrapper_int__int__;
    let args = args.as_ptr() as *mut i32;
    {
        return std_reference_wrapper_int__int__::operator_call_4_int(
            LvalueRef::bind(&raw const (*f)),
            RvalueRef::bind(args),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(
    f: LvalueRef<std_reference_wrapper_int__int__>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut std_reference_wrapper_int__int__;
    let args = args.as_ptr() as *mut i32;
    {
        return std_reference_wrapper_int__int__::operator_call_4_int(
            LvalueRef::bind(&raw const (*f)),
            RvalueRef::bind(args),
        );
    }
    panic!("ub: non-void function does not return a value")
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
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<std_reference_wrapper_int__int__noexcept_>,
    ) {
        let f = f.as_ptr() as *mut std_reference_wrapper_int__int__noexcept_;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class_std_reference_wrapper_int__int__noexcept_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class_std_reference_wrapper_int__int__noexcept_(
        f: RvalueRef<std_reference_wrapper_int__int__noexcept_>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut std_reference_wrapper_int__int__noexcept_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ >::zero_init()));
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: std_reference_wrapper_int__int__noexcept_,
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
            >(c"St19__cpp2rust_callableISt17reference_wrapperIDoFiiEEiJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_, __base) as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<std_reference_wrapper_int__int__noexcept_>>,
    ) {
        let f = f.as_ptr() as *const std_reference_wrapper_int__int__noexcept_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<std_reference_wrapper_int__int__noexcept_>,
    ) {
        let f = f.as_ptr() as *mut std_reference_wrapper_int__int__noexcept_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        {
            return std_reference_wrapper_int__int__noexcept_::operator_call_4_int(
                LvalueRef::bind(&raw const (*this).f_),
                RvalueRef::bind(&mut args),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_ >::zero_init()));
                std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        return LvalueRef::bind(
            (type_info_of_2(c"St17reference_wrapperIDoFiiEE".as_ptr())).as_ptr()
                as *const std_type_info,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std_reference_wrapper_int__int__noexcept___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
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
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__;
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
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
pub unsafe fn get_4(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reference_wrapper_int__int__ {
    function_: Option<unsafe fn(i32) -> i32>,
}
impl std_reference_wrapper_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self, function: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).function_).write(function);
    }
    pub unsafe fn to_Optionunsafefni32_i32(
        this: LvalueRef<Const<Self>>,
    ) -> Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__;
        return (*this).function_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__;
        return (*this).function_;
    }
    pub unsafe fn operator_call_4_int(this: LvalueRef<Const<Self>>, params: RvalueRef<i32>) -> i32 {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__;
        let params = params.as_ptr() as *mut i32;
        return ((*this).function_).unwrap()(*params);
    }
    pub unsafe fn operator_call_4_int_ref(
        this: LvalueRef<Const<Self>>,
        params: LvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__;
        let params = params.as_ptr() as *mut i32;
        return ((*this).function_).unwrap()(*params);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reference_wrapper_int__int__noexcept_ {
    function_: Option<unsafe fn(i32) -> i32>,
}
impl std_reference_wrapper_int__int__noexcept_ {
    pub unsafe fn constructor_1(this: *mut Self, function: Option<unsafe fn(i32) -> i32>) {
        (&raw mut (*this).function_).write(function);
    }
    pub unsafe fn operator_call_4_int(this: LvalueRef<Const<Self>>, params: RvalueRef<i32>) -> i32 {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__noexcept_;
        let params = params.as_ptr() as *mut i32;
        return ((*this).function_).unwrap()(*params);
    }
    pub unsafe fn operator_call_4_int_ref(
        this: LvalueRef<Const<Self>>,
        params: LvalueRef<i32>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_reference_wrapper_int__int__noexcept_;
        let params = params.as_ptr() as *mut i32;
        return ((*this).function_).unwrap()(*params);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____
{
    function_: Option<
        unsafe fn(
            LvalueRef<Vec<libc::c_char>>,
            ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
        ),
    >,
}
impl std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1(this: *mut Self, function: Option<unsafe fn(LvalueRef<Vec<libc::c_char> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)> , ) { (&raw mut (*this).function_).write(  function   ); } pub unsafe fn operator_call_4_class_std_basic_string_char__ref_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , params_0: LvalueRef<Vec<libc::c_char> >, params_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *const std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____  ; let params_0 =  params_0.as_ptr() as *mut Vec<libc::c_char>  ; let params_1 =  params_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; { temporary!(__tmp_0: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());  { let __callee =   ( * this ) . function_   ; temporary!(__tmp_0, std_unique_ptr_int__std_default_delete_int__::constructor_6(&raw mut __tmp_0, RvalueRef::bind(params_1 )) ); __callee .unwrap() ( LvalueRef ::bind ( params_0 ) , ParameterObject::bind(& mut __tmp_0) , ) }   } ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: EmptyObject,
}
pub static mut _1_5: std::cell::LazyCell<std___cpp2rust_placeholder_1_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: LvalueRef<std_reference_wrapper_int__int__ >, bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f =  f.as_ptr() as *mut std_reference_wrapper_int__int__  ; let bound =  bound.as_ptr() as *const std___cpp2rust_placeholder_1_  ; (&raw mut (*this).f_).write(  * f   ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__
{
    pub __base: EmptyBase<
        std___cpp2rust_bind_result_std___cpp2rust_deduced__std_reference_wrapper_int__int____void_,
    >,
    f_: std_reference_wrapper_int__int__,
    bound_: std_tuple_std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i32  ; return std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_reference_wrapper_int__int____struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_reference_wrapper_int__int____struct_std___cpp2rust_placeholder_1____0_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0_ , args: RvalueRef<i32 >, ) -> i32 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i32  ; let bound : *mut std_tuple_std___cpp2rust_placeholder_1__ = & mut ( * self_ ) . bound_ ;
;
;
{ return __invoke_1 ( LvalueRef ::bind ( & mut ( * self_ ) . f_ ) , RvalueRef ::bind (  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind (  (get_4 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ) , ) ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn __cpp2rust_nth_argument_6(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_ptr() as *mut i32;
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i32;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_6(RvalueRef::bind(args))).as_ptr() as *mut i32
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_deduced {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_reference_wrapper_int__int____void_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ { }pub unsafe fn bind_7 ( f: LvalueRef<std_reference_wrapper_int__int__ >, args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__{
    let f = f.as_ptr() as *mut std_reference_wrapper_int__int__;
    let args = args.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(f ), LvalueRef::bind(args )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_8(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn twice_9(mut x: i32) -> i32 {
    return (2) * (x);
}
pub unsafe fn next_10(mut x: i32) -> i32 {
    return (x) + (1);
}
pub unsafe fn append_11(
    s: LvalueRef<Vec<libc::c_char>>,
    p: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) {
    let p = p.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let s = s.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*s).append_chars(
                (*temporary!(
                    __tmp_1 = i32::format_into(
                        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind(&raw const (*p)),
                        ))
                        .as_ptr() as *mut i32),
                        &mut std::fmt::NumBuffer::new()
                    )
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
                ))
                .chars(),
            );
        }
    };
}
pub unsafe fn apply_12(mut f: std_reference_wrapper_int__int__noexcept_, mut x: i32) -> i32 {
    return std_reference_wrapper_int__int__noexcept_::operator_call_4_int_ref(
        LvalueRef::bind(&raw const f),
        LvalueRef::bind(&mut x),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        f,
        std_reference_wrapper_int__int__::constructor_1(Some(twice_9 as unsafe fn(i32) -> i32))
    );
    let mut copy: std_reference_wrapper_int__int__ = f;
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_reference_wrapper_int__int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_2 = 4);
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(&raw const f),
                    RvalueRef::bind(&mut __tmp_2),
                )
            },
            {
                let __object =
                    &(*(temporary!(__tmp_3 = ref_13(Some(twice_9 as unsafe fn(i32) -> i32),))));
                temporary!(__tmp_4 = 5);
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_4),
                )
            },
            (std_reference_wrapper_int__int__::get(LvalueRef::bind(&raw const copy))).unwrap()(6),
            apply_12(ref_14(Some(next_10 as unsafe fn(i32) -> i32)), 7),
        )
    };
    copy = {
        let mut __v: std_reference_wrapper_int__int__ = ZeroInitialization::zero_init();
        std_reference_wrapper_int__int__::constructor_1(
            &raw mut __v,
            Some(next_10 as unsafe fn(i32) -> i32),
        );
        __v
    };
    let plain: Option<unsafe fn(i32) -> i32> =
        std_reference_wrapper_int__int__::to_Optionunsafefni32_i32(LvalueRef::bind(
            &raw const copy,
        ));
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_5 = 1);
                std_reference_wrapper_int__int__::operator_call_4_int(
                    LvalueRef::bind(&raw const copy),
                    RvalueRef::bind(&mut __tmp_5),
                )
            },
            (plain).unwrap()(2),
            ((std_reference_wrapper_int__int__::get(LvalueRef::bind(&raw const copy)))
                == (Some(next_10 as unsafe fn(i32) -> i32))) as i32,
        )
    };
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"n".as_ptr(),
        (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    let mut add : std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ = ref_15 ( Some(append_11 as unsafe fn(LvalueRef<Vec<libc::c_char> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)) , ) ;
    {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let __object = &raw const add;
            temporary!(__tmp_6, {
                temporary!(__tmp_7 = 3);
                make_unique_8(&raw mut __tmp_6, RvalueRef::bind(&mut __tmp_7))
            });
            std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____ :: operator_call_4_class_std_basic_string_char__ref_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut text ) , RvalueRef ::bind ( & mut __tmp_6 ) , )
        }
    };
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (text).as_ptr());
    object!(all, CxxVector<std_reference_wrapper_int__int__>, |all| {
        temporary!(__tmp_8: [ std_reference_wrapper_int__int__ ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            all,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_8, {
                    std_reference_wrapper_int__int__::constructor_1(
                        &raw mut (*&raw mut __tmp_8)[0],
                        Some(twice_9 as unsafe fn(i32) -> i32),
                    );
                    std_reference_wrapper_int__int__::constructor_1(
                        &raw mut (*&raw mut __tmp_8)[1],
                        Some(next_10 as unsafe fn(i32) -> i32),
                    );
                    (&raw mut (*&raw mut __tmp_8)[2]).write(f);
                }) as *const std_reference_wrapper_int__int__,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut x: i32 = 1;
    {
        let mut __begin1: RandomAccessIterator<std_reference_wrapper_int__int__> = (all).begin();
        let mut __end1: RandomAccessIterator<std_reference_wrapper_int__int__> = (all).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let g: *mut std_reference_wrapper_int__int__ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut std_reference_wrapper_int__int__));
            x = std_reference_wrapper_int__int__::operator_call_4_int_ref(
                LvalueRef::bind(&raw const (*g)),
                LvalueRef::bind(&mut x),
            );
        }
    }
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_9 = (v).begin());
                temporary!(__tmp_10 = (v).end());
                temporary!(__tmp_11 = (v).begin());
                transform_16(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                    ParameterObject::bind(&mut __tmp_11),
                    ref_13(Some(twice_9 as unsafe fn(i32) -> i32)),
                )
            };
        }
    };
    object!(h, std_function_int__int__, |h| {
        temporary!(__tmp_12: std_reference_wrapper_int__int__noexcept_ = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_1(
            h,
            RvalueRef::bind(temporary!(
                __tmp_12 = ref_14(Some(next_10 as unsafe fn(i32) -> i32),)
            )),
        )
    });
    {
        temporary!(__tmp_13: std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
            x,
            *(v).element(2_usize),
            std_function_int__int__::operator_call(LvalueRef::bind(&raw const h), 8),
            {
                let __object = &mut (*(temporary!(
                    __tmp_13 = bind_7(
                        LvalueRef::bind(&mut f),
                        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_5))),
                    )
                )));
                temporary!(__tmp_14 = 9);
                std___cpp2rust_bind_std___cpp2rust_deduced__std_reference_wrapper_int__int____std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_14 ) , )
            },
        )
    };
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_reference_wrapper_int__int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_15 = 10);
                invoke_17(LvalueRef::bind(&mut f), RvalueRef::bind(&mut __tmp_15))
            }) + ({
                temporary!(__tmp_16 = ref_13(Some(twice_9 as unsafe fn(i32) -> i32),));
                temporary!(__tmp_17 = 1);
                __invoke_0(
                    RvalueRef::bind(&mut __tmp_16),
                    RvalueRef::bind(&mut __tmp_17),
                )
            }),
        )
    };
    0
}
pub unsafe fn invoke_17(
    f: LvalueRef<std_reference_wrapper_int__int__>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_ptr() as *mut std_reference_wrapper_int__int__;
    let args = args.as_ptr() as *mut i32;
    return __invoke_1(LvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn transform_16(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: std_reference_wrapper_int__int__,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let out = out.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) =
                std_reference_wrapper_int__int__::operator_call_4_int_ref(
                    LvalueRef::bind(&raw const op),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                );
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn ref_13(object: Option<unsafe fn(i32) -> i32>) -> std_reference_wrapper_int__int__ {
    return {
        let mut __v: std_reference_wrapper_int__int__ = ZeroInitialization::zero_init();
        std_reference_wrapper_int__int__::constructor_1(&raw mut __v, object);
        __v
    };
}
pub unsafe fn ref_14(
    object: Option<unsafe fn(i32) -> i32>,
) -> std_reference_wrapper_int__int__noexcept_ {
    return {
        let mut __v: std_reference_wrapper_int__int__noexcept_ = ZeroInitialization::zero_init();
        std_reference_wrapper_int__int__noexcept_::constructor_1(&raw mut __v, object);
        __v
    };
}pub unsafe fn ref_15 ( object : Option<unsafe fn(LvalueRef<Vec<libc::c_char> >,ParameterObject<std_unique_ptr_int__std_default_delete_int__ >,)> , ) -> std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____{
    return {
        let mut __v: std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____  = ZeroInitialization::zero_init();
        std_reference_wrapper_void__std_basic_string_char__ref__std_unique_ptr_int__std_default_delete_int____::constructor_1(&raw mut __v, object ) ;
        __v
    };
}
pub unsafe fn allocator_allocate_18(
    self_: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_reference_wrapper_int__int__ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_reference_wrapper_int__int__>;
    return <CxxAllocator<std_reference_wrapper_int__int__> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_19(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_20(
    _a0: LvalueRef<Const<CxxAllocator<std_reference_wrapper_int__int__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_reference_wrapper_int__int__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_reference_wrapper_int__int__>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_21(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: *mut std_reference_wrapper_int__int__,
    args: LvalueRef<Const<std_reference_wrapper_int__int__>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_reference_wrapper_int__int__>;
    let args = args.as_ptr() as *const std_reference_wrapper_int__int__;
    {
        let __p: *mut std_reference_wrapper_int__int__ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_23(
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
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: *mut std_reference_wrapper_int__int__,
    args: RvalueRef<std_reference_wrapper_int__int__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_reference_wrapper_int__int__>;
    let args = args.as_ptr() as *mut std_reference_wrapper_int__int__;
    {
        let __p: *mut std_reference_wrapper_int__int__ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_25(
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
pub unsafe fn allocator_destroy_26(
    _a0: LvalueRef<CxxAllocator<std_reference_wrapper_int__int__>>,
    mut object: *mut std_reference_wrapper_int__int__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_reference_wrapper_int__int__>;
}
pub unsafe fn allocator_destroy_27(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn type_info_of_2(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_28 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_29);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_29)) = {
        let __p: *mut Node_28 = Box::leak(Box::new(<Node_28>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_29));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_29))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_28 {
    pub info: std_type_info,
    pub next: *mut Node_28,
}
static mut first_29: std::cell::LazyCell<*mut Node_28> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<(LvalueRef<Const<Self>>,)> for std_reference_wrapper_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_reference_wrapper_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl ConversionFunction<Self> for std_reference_wrapper_int__int__ {
    unsafe fn convert(__return: *mut Self, from: RvalueRef<Self>) {
        let from = from.as_ptr() as *mut Self;
        __return.write(*from);
    }
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _1_5);
}
