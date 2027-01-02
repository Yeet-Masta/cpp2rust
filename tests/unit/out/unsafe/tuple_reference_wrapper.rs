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
    f: RvalueRef<Option<unsafe fn(LvalueRef<NoCopy>)>>,
    args: RvalueRef<*mut NoCopy>,
) {
    let f = f.as_ptr() as *mut Option<unsafe fn(LvalueRef<NoCopy>)>;
    let args = args.as_ptr() as *mut *mut NoCopy;
    {
        (*f).unwrap()(LvalueRef::bind(*args));
        return;
    }
}
pub unsafe fn __invoke_1(
    f: LvalueRef<Option<unsafe fn(LvalueRef<NoCopy>)>>,
    args: LvalueRef<NoCopy>,
) {
    let f = f.as_ptr() as *mut Option<unsafe fn(LvalueRef<NoCopy>)>;
    let args = args.as_ptr() as *mut NoCopy;
    {
        (*f).unwrap()(LvalueRef::bind(args));
        return;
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
impl std_function_void____ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >,
    ) {
        let f =  f.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        (&raw mut (*this).callable_).write(std_function_void____::make_17_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__void__ptr__struct_NoCopy_ref___class_std_reference_wrapper_struct_NoCopy___ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void____ {
    callable_: *mut std___cpp2rust_callable_base_void_,
}
impl std_function_void____ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_function_void____;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
        return;
    }
    unsafe fn make_17_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__void__ptr__struct_NoCopy_ref___class_std_reference_wrapper_struct_NoCopy___(
        f: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let f =  f.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ >::zero_init()));
                std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_void_;
    }
}
impl Destructible for std_function_void____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_void____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_void_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_void_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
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
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void_) {
        let __p = __p as *mut std___cpp2rust_callable_base_void_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_void_;
        let __p = __p as *mut std___cpp2rust_callable_base_void_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_void_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_void_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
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
pub struct std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ { pub __base : std___cpp2rust_callable_base_void_ , f_ : std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ , }
impl std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ { const __VTABLE_0: std___cpp2rust_callable_base_void__VTable = std___cpp2rust_callable_base_void__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>(c"St19__cpp2rust_callableISt15__cpp2rust_bindISt18__cpp2rust_deducedPFvR6NoCopyEJSt17reference_wrapperIS2_EEEvJEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_void_  , std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ), ) },clone: |__this, | unsafe { std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_void_  , std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_void_  , std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_, __base) as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>, ) { std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  , __base) as *mut std___cpp2rust_callable_base_void_  ), ) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>>, )  -> *mut std___cpp2rust_callable_base_void_ { std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  , __base) as *const std___cpp2rust_callable_base_void_  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  , __base) as *const std___cpp2rust_callable_base_void_  ), ) } }
impl std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void_  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >>, ) { let f =  f.as_ptr() as *const std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ; std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::__VTABLE_0)); (&raw mut (*this).f_).write(  * f   ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >, ) { let f =  f.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ; std___cpp2rust_callable_base_void_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::__VTABLE_0)); std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(f )) ;
} pub unsafe fn call ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; { std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ :: operator_call_2 ( LvalueRef::bind(&raw mut ( * this ) . f_ ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void_ { let this =  this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ >::zero_init())); std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void_   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this =  this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; return LvalueRef ::bind (  (type_info_of_2 ( c"St15__cpp2rust_bindISt18__cpp2rust_deducedPFvR6NoCopyEJSt17reference_wrapperIS1_EEE" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; std___cpp2rust_callable_base_void_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_  ; std___cpp2rust_callable_base_void_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy____void_::__VTABLE_0)); std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::constructor_4(&raw mut (*this).f_, RvalueRef::bind(& mut ( * _a0 ) . f_ )) ;
} }
pub static mut in_place_index_3: libcc2rs::LazyStatic<std_in_place_index_t_0_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut NoCopy>,
    ) {
        let first = first.as_ptr() as *mut *mut NoCopy;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut NoCopy,
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__;
        (&raw mut (*this).element).write((*_a0).element);
    }
}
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
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__>,
) -> LvalueRef<*mut NoCopy> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__>>,
) -> LvalueRef<Const<*mut NoCopy>> {
    let elements =
        elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std_reference_wrapper_NoCopy__ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut NoCopy>) {
        let values = values.as_ptr() as *mut *mut NoCopy;
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_reference_wrapper_NoCopy___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_reference_wrapper_NoCopy__ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__,
}
impl std_tuple_std_reference_wrapper_NoCopy__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_reference_wrapper_NoCopy__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_NoCopy__::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
    unsafe fn __assign_28_class_std_reference_wrapper_struct_NoCopy__0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_NoCopy__>>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        let other = other.as_ptr() as *const std_tuple_std_reference_wrapper_NoCopy__;
        (*((__cpp2rust_element_4(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut *mut NoCopy)) = *((__cpp2rust_element_5(LvalueRef::bind(&(*other).__elements)))
            .as_ptr() as *const *mut NoCopy);
    }
    unsafe fn __assign_moved_30_class_std_reference_wrapper_struct_NoCopy__0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_reference_wrapper_NoCopy__>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        let other = other.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        (*((__cpp2rust_element_4(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
            as *mut *mut NoCopy)) =
            *((__cpp2rust_element_4(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                as *mut *mut NoCopy);
    }
}
impl CopyAssignable for std_tuple_std_reference_wrapper_NoCopy__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_NoCopy__>>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_NoCopy__> {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        let other = other.as_ptr() as *const std_tuple_std_reference_wrapper_NoCopy__;
        std_tuple_std_reference_wrapper_NoCopy__::__assign_28_class_std_reference_wrapper_struct_NoCopy__0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_std_reference_wrapper_NoCopy__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_reference_wrapper_NoCopy__>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_NoCopy__> {
        let this = this.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        let other = other.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
        std_tuple_std_reference_wrapper_NoCopy__::__assign_moved_30_class_std_reference_wrapper_struct_NoCopy__0 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn get_6(
    t: LvalueRef<std_tuple_std_reference_wrapper_NoCopy__>,
) -> LvalueRef<*mut NoCopy> {
    let t = t.as_ptr() as *mut std_tuple_std_reference_wrapper_NoCopy__;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut *mut NoCopy,
    );
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(LvalueRef<NoCopy >,)> , bound: RvalueRef<*mut NoCopy >, ) { let bound =  bound.as_ptr() as *mut *mut NoCopy  ; (&raw mut (*this).f_).write(f ); std_tuple_std_reference_wrapper_NoCopy__::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__
{
    pub __base: EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced_>,
    f_: Option<unsafe fn(LvalueRef<NoCopy>)>,
    bound_: std_tuple_std_reference_wrapper_NoCopy__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ; (&raw mut (*this).f_).write(  ( * _a0 ) . f_   ); std_tuple_std_reference_wrapper_NoCopy__::constructor_5(&raw mut (*this).bound_, RvalueRef::bind(& mut ( * _a0 ) . bound_ )) ;
} pub unsafe fn operator_call_2 ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ; std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__void__ptr__struct_NoCopy_ref___class_std_reference_wrapper_struct_NoCopy____0 ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , ) ;
return ;
;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__void__ptr__struct_NoCopy_ref___class_std_reference_wrapper_struct_NoCopy____0 ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ; let bound : *mut std_tuple_std_reference_wrapper_NoCopy__ = & mut ( * self_ ) . bound_ ;
;
;
{ __invoke_1 ( LvalueRef ::bind ( & mut ( ( * self_ ) . f_ ) ) , LvalueRef ::bind (  (std___cpp2rust_bound_std_reference_wrapper_NoCopy___void_::get_1_class_std_reference_wrapper_struct_NoCopy_ ( LvalueRef ::bind (  (get_6 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut *mut NoCopy   ) , ) ).as_ptr() as *mut NoCopy   ) , ) ;
return ;
;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_NoCopy___result_std_reference_wrapper_NoCopy__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_NoCopy___result_const_std_reference_wrapper_NoCopy__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_NoCopy___result_volatile_std_reference_wrapper_NoCopy__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_NoCopy___result_const_volatile_std_reference_wrapper_NoCopy__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_NoCopy___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_std_reference_wrapper_NoCopy___void_ {
    pub unsafe fn get_1_class_std_reference_wrapper_struct_NoCopy_(
        bound: LvalueRef<*mut NoCopy>,
    ) -> LvalueRef<NoCopy> {
        let bound = bound.as_ptr() as *mut *mut NoCopy;
        return LvalueRef::bind(*bound);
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
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ { }pub unsafe fn bind_7 ( f : Option<unsafe fn(LvalueRef<NoCopy >,)> , args: RvalueRef<*mut NoCopy >, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__{
    let args = args.as_ptr() as *mut *mut NoCopy;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args )) ;
        __v
    };
}
pub static mut __is_ratio_v_8: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
pub static mut __is_ratio_v_9: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
pub static mut __is_ratio_v_10: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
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
            LvalueRef::bind((generic_category_12()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_12()).as_ptr() as *const std_error_category),
            }
        }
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
            LvalueRef::bind((system_category_13()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_13()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_14(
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
            temporary!(__tmp_0: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_14(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(condition))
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
            let mut __tmp_1 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_1,
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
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
            let mut __tmp_2 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_12()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_12() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_15);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_15)).__base);
}
pub unsafe fn system_category_13() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_16);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_16)).__base);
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
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_3,)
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
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_4 = {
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
                                __tmp_5,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_5,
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
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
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
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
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
static mut category_15: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_15,
                )))
            });
            __static
        }
    });
static mut category_16: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_16,
                )))
            });
            __static
        }
    });
pub unsafe fn __cpp2rust_check_thread_17(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_12()).as_ptr() as *const std_error_category),
                );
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        f: Option<unsafe fn(LvalueRef<NoCopy>)>,
        values: RvalueRef<*mut NoCopy>,
    ) {
        let values = values.as_ptr() as *mut *mut NoCopy;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::__VTABLE_0));
        (&raw mut (*this).f_).write(f);
        std_tuple_std_reference_wrapper_NoCopy__::constructor_3_1(
            &raw mut (*this).args_,
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    pub __base: std___cpp2rust_thread_main,
    f_: Option<unsafe fn(LvalueRef<NoCopy>)>,
    args_: std_tuple_std_reference_wrapper_NoCopy__,
}
impl std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<
            std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
        >(c"St22__cpp2rust_thread_callIPFvR6NoCopyEJSt17reference_wrapperIS0_EEE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__, __base) as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__>() { return __p.cast(); }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__, __base) as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__, __base) as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| unsafe {
            std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__, __base) as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ), )
        },
    };
    pub unsafe fn run_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
        >,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  , __base) as *mut std___cpp2rust_thread_main  ), )
    }
}
impl std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::call_3_0(
            LvalueRef::bind(this),
            <std___cpp2rust_indices_0_>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
        std_tuple_std_reference_wrapper_NoCopy__::constructor_5(
            &raw mut (*this).args_,
            RvalueRef::bind(&mut (*_a0).args_),
        );
    }
    unsafe fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) {
        let this =  this.as_ptr() as *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  ;
        {
            let _f: *mut Option<unsafe fn(LvalueRef<NoCopy>)> = &mut ((*this).f_);
            let _args: *mut *mut NoCopy =
                (get_6(LvalueRef::bind(&mut (*this).args_))).as_ptr() as *mut *mut NoCopy;
            __invoke_0(RvalueRef::bind(_f), RvalueRef::bind(_args))
        };
    }
}
pub unsafe fn __cpp2rust_run_thread_18(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        f: Option<unsafe fn(LvalueRef<NoCopy>)>,
        args: RvalueRef<*mut NoCopy>,
    ) {
        let args = args.as_ptr() as *mut *mut NoCopy;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__  = Box::leak(Box::new(<std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ >::zero_init())); std___cpp2rust_thread_call_void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__::constructor_1_1(__p, f , RvalueRef::bind(args )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_17 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_18 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_19(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_ne_20(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_eq_19(_a, b)
    });
}
pub unsafe fn operator_lt_21(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) < (b.thread_);
}
pub unsafe fn operator_gt_22(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return {
        let _a: std_thread_id = b;
        operator_lt_21(_a, a)
    };
}
pub unsafe fn operator_le_23(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = b;
        operator_lt_21(_a, a)
    });
}
pub unsafe fn operator_ge_24(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_lt_21(_a, b)
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_19(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_17(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_17(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct NoCopy {
    pub v: i32,
}
impl NoCopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<NoCopy>) {
        let _a0 = _a0.as_ptr() as *mut NoCopy;
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl Default for NoCopy {
    fn default() -> Self {
        unsafe { NoCopy { v: 3 } }
    }
}
pub unsafe fn show_25(n: LvalueRef<NoCopy>) {
    let n = n.as_ptr() as *mut NoCopy;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*n).v);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: NoCopy = <NoCopy>::default();
    object!(w, std_thread, |w| {
        temporary!(__tmp_8: *mut NoCopy = ZeroInitialization::zero_init());
        std_thread::constructor_2_1(
            w,
            Some(show_25 as unsafe fn(LvalueRef<NoCopy>)),
            RvalueRef::bind(temporary!(__tmp_8 = ref_26(LvalueRef::bind(&mut n),))),
        )
    });
    std_thread::join(LvalueRef::bind(&raw mut w));
    object!(g, std_function_void____, |g| {
        temporary!(__tmp_10: *mut NoCopy = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_bind_std___cpp2rust_deduced__void__ptr__NoCopy_ref___std_reference_wrapper_NoCopy__ = ZeroInitialization::zero_init());
        std_function_void____::constructor_5_1(
            g,
            RvalueRef::bind(temporary!(
                __tmp_9 = {
                    temporary!(__tmp_10 = ref_26(LvalueRef::bind(&mut n),));
                    bind_7(
                        Some(show_25 as unsafe fn(LvalueRef<NoCopy>)),
                        RvalueRef::bind(&mut __tmp_10),
                    )
                }
            )),
        )
    });
    std_function_void____::operator_call(LvalueRef::bind(&raw const g));
    0
}
pub unsafe fn ref_26(object: LvalueRef<NoCopy>) -> *mut NoCopy {
    let object = object.as_ptr() as *mut NoCopy;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn type_info_of_2(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_27 = *libcc2rs::LazyStatic::get(&raw mut first_28);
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
    (*libcc2rs::LazyStatic::get(&raw mut first_28)) = {
        let __p: *mut Node_27 = Box::leak(Box::new(<Node_27>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*libcc2rs::LazyStatic::get(&raw mut first_28));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_28))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_27 {
    pub info: std_type_info,
    pub next: *mut Node_27,
}
static mut first_28: libcc2rs::LazyStatic<*mut Node_27> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_function_void____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut in_place_index_3);
    libcc2rs::LazyStatic::get(&raw mut __is_ratio_v_8);
    libcc2rs::LazyStatic::get(&raw mut __is_ratio_v_9);
    libcc2rs::LazyStatic::get(&raw mut __is_ratio_v_10);
}
