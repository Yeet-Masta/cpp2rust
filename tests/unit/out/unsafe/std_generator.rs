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
pub struct std_identity {
    __empty: u8,
}
impl std_identity {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut i32);
        return RvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: u8,
}
pub static mut default_sentinel_0: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { pub __base : std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , pub __base_1 : std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , pub __base_2 : std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , pub _M_current : std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator , _M_length : i64 , }
impl Upcast<std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn upcast(__p: *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (base_ptr!(__p, __base) as *mut std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn downcast(__p: *mut std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (derived_ptr!(__p, std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base) as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl Upcast<std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn upcast(__p: *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (base_ptr!(__p, __base_1) as *mut std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn downcast(__p: *mut std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (derived_ptr!(__p, std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base_1) as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl Upcast<std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn upcast(__p: *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (base_ptr!(__p, __base_2) as *mut std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { unsafe fn downcast(__p: *mut std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) -> *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  { (derived_ptr!(__p, std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base_2) as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ) } }
impl std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { pub unsafe fn constructor_2(this: *mut Self, i_: ParameterObject<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >, mut n_: i64 , ) { let i_ = (i_.as_ptr() as *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator ); (&raw mut (*this).__base).write(<std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); (&raw mut (*this).__base_1).write(<std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); (&raw mut (*this).__base_2).write(<std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_5(&raw mut (*this)._M_current, RvalueRef::bind(i_ )) ;
(&raw mut (*this)._M_length).write(n_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } } pub unsafe fn base_5 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >> { let this = (this.as_ptr() as *const std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); return LvalueRef ::bind ( & ( * this ) . _M_current ) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , ) -> i64 { let this = (this.as_ptr() as *const std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); return ( * this ) . _M_length ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> RvalueRef<i32 > { let this = (this.as_ptr() as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return RvalueRef ::bind ( & mut ( * ((std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<i32 > { let this = (this.as_ptr() as *const std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return RvalueRef ::bind ( & mut ( * ((std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > { let this = (this.as_ptr() as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
( * this ) . _M_length .prefix_dec() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_12 ( this: LvalueRef<Self> , mut _a0 : i32 , ) { let this = (this.as_ptr() as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } ( * this ) . _M_length .prefix_dec() ;
match ::libcc2rs::catch::<()>(&["...", ], || unsafe { std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , 0 , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { ( * this ) . _M_length .prefix_inc() ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >, ) { let _a0 = (_a0.as_ptr() as *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).__base_1).write(( * _a0 ) . __base_1 ); (&raw mut (*this).__base_2).write(( * _a0 ) . __base_2 ); std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_5(&raw mut (*this)._M_current, RvalueRef::bind(& mut ( * _a0 ) . _M_current )) ;
(&raw mut (*this)._M_length).write(( * _a0 ) . _M_length ); } }
pub unsafe fn __invoke_1(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(f: LvalueRef<*mut FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return reference_wrapper_operator_Call_3(LvalueRef::bind(f), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut disable_sized_range_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: u8,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_generator_int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_generator_const_int_ref__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_generator_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_generator_int__Iterator,
        t_: LvalueRef<std_generator_int__void__void_>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_generator_int__void__void_);
        {
            {
                std_generator_int__void__void_::begin(LvalueRef::bind(&raw mut (*t_)), __return);
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_generator_const_int_ref__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_generator_const_int_ref__Iterator,
        t_: LvalueRef<std_generator_const_int_ref__void__void_>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        {
            {
                std_generator_const_int_ref__void__void_::begin(
                    LvalueRef::bind(&raw mut (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
        t_: LvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        {
            {
                std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , __return , ) ;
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
pub struct std_ranges___access__End {
    __empty: u8,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_generator_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_generator_const_int_ref__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_generator_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_generator_int__void__void_>,
    ) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_generator_int__void__void_);
        {
            {
                return std_generator_int__void__void_::end(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_generator_const_int_ref__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_generator_const_int_ref__void__void_>,
    ) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        {
            {
                return std_generator_const_int_ref__void__void_::end(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) -> std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
    {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        {
            {
                return std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: u8,
}
pub static mut begin_6: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_7: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_8: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_9: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_int__void__void__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_int_ref__void__void__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_const_int_ref__void__void__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_generator_const_int_ref__int__void__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____
{
    __empty: u8,
}
pub static mut enable_view_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CBegin {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CEnd {
    __empty: u8,
}
pub static mut cbegin_12: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_13: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: u8,
}
pub static mut advance_14: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: u8,
}
pub static mut distance_15: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: u8,
}
pub static mut prev_16: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___find_if_fn {
    __empty: u8,
}
impl std_ranges___find_if_fn {
    pub unsafe fn operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_generator_int__Iterator,
        first_: ParameterObject<std_generator_int__Iterator>,
        mut last_: std_default_sentinel_t,
        mut pred_: *mut FnPtr<fn(i32) -> i32>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut std_generator_int__Iterator);
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while (!({
            let _i: *const std_generator_int__Iterator = first_;
            operator_eq_17(LvalueRef::bind(_i), last_)
        })) && (!(__invoke_2(
            LvalueRef::bind(&mut pred_),
            RvalueRef::bind(
                ((__invoke_1(
                    LvalueRef::bind(&mut proj_),
                    RvalueRef::bind(
                        &mut (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                            &raw const (*first_),
                        )))
                        .as_ptr() as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32),
            ),
        ) != 0))
        {
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut (*first_)));
        }
        std_generator_int__Iterator::constructor_2(__return, RvalueRef::bind(first_));
        return;
    }
}
pub static mut find_if_18: std::cell::LazyCell<std_ranges___find_if_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___find_if_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ {
    pub range: *mut std_generator_int__void__void_,
    pub allocator: CxxAllocator<u8>,
}
impl std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<
            std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ );
        (&raw mut (*this).range).write((*_a0).range);
        (&raw mut (*this).allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__
{
    pub range: *mut CxxVector<i32>,
    pub allocator: CxxAllocator<u8>,
}
impl std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ );
        (&raw mut (*this).range).write((*_a0).range);
        (&raw mut (*this).allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__
{
    pub range: *mut std_generator_const_int_ref__void__void_,
    pub allocator: CxxAllocator<u8>,
}
impl
    std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__
{
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ );
        (&raw mut (*this).range).write((*_a0).range);
        (&raw mut (*this).allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator));
            }
        });
    }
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
        let this = (this.as_ptr() as *mut std_coroutine_handle_void_);
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        return libcc2rs::coroutine::done(((*this).address_));
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        libcc2rs::coroutine::resume(((*this).address_));
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        libcc2rs::coroutine::resume(((*this).address_));
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_void_);
        libcc2rs::coroutine::destroy(((*this).address_));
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
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
        return true;
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
        return false;
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
    }
    pub unsafe fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
        return LvalueRef::bind(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_noop_promise_19)),
        );
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *const std_coroutine_handle_std_noop_coroutine_promise_);
        return (*this).address_;
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::noop(),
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
pub struct std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<std_generator_int__promise_type>,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let promise = (promise.as_ptr() as *mut std_generator_int__promise_type);
        return std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                ((promise) as *mut ::libc::c_void),
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_int__void__void__promise_type_ =
            <std_coroutine_handle_std_generator_int__void__void__promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        return libcc2rs::coroutine::done(((*this).address_));
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        libcc2rs::coroutine::resume(((*this).address_));
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        libcc2rs::coroutine::destroy(((*this).address_));
    }
    pub unsafe fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_int__promise_type> {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int__void__void__promise_type_);
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise(((*this).address_)))
                as *mut std_generator_int__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_generator_int__void__void__promise_type_ {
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
pub struct std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<std_generator_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { let promise = (promise.as_ptr() as *mut std_generator_std_basic_string_char___promise_type ); return std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise((( (promise ) as *mut ::libc::c_void ) )) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { let mut result : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = <std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); return ! ( ( ( * this ) . address_ ).is_null() ) ;
} pub unsafe fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); return libcc2rs::coroutine::done((( * this ) . address_ )) ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); libcc2rs::coroutine::resume((( * this ) . address_ )) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); libcc2rs::coroutine::destroy((( * this ) . address_ )) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_generator_std_basic_string_char___promise_type > { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ ); return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise((( * this ) . address_ )) ) as *mut std_generator_std_basic_string_char___promise_type ) ) ) ;
} }
impl Default for std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { fn default() -> Self { unsafe { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_
{
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn from_promise ( promise: LvalueRef<std_generator_const_std_basic_string_char__ref__promise_type >, ) -> std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { let promise = (promise.as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type ); return std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise((( (promise ) as *mut ::libc::c_void ) )) , ) ;
} pub unsafe fn from_address ( mut address : *mut ::libc::c_void , ) -> std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { let mut result : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ = <std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ >::default() ;
;
;
result . address_ = address ;
return result ;
} pub unsafe fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); return std_coroutine_handle_void_::from_address ( ( * this ) . address_ , ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); return ! ( ( ( * this ) . address_ ).is_null() ) ;
} pub unsafe fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); return libcc2rs::coroutine::done((( * this ) . address_ )) ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); libcc2rs::coroutine::resume((( * this ) . address_ )) ;
} pub unsafe fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); libcc2rs::coroutine::destroy((( * this ) . address_ )) ;
} pub unsafe fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_generator_const_std_basic_string_char__ref__promise_type > { let this = (this.as_ptr() as *const std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ ); return LvalueRef ::bind ( & mut ( * ( ( libcc2rs::coroutine::promise((( * this ) . address_ )) ) as *mut std_generator_const_std_basic_string_char__ref__promise_type ) ) ) ;
} }
impl Default for std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { fn default() -> Self { unsafe { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { address_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<std_generator_int_ref__promise_type>,
    ) -> std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
        let promise = (promise.as_ptr() as *mut std_generator_int_ref__promise_type);
        return std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address(
            <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise(
                ((promise) as *mut ::libc::c_void),
            ),
        );
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ =
            <std_coroutine_handle_std_generator_int_ref__void__void__promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        return libcc2rs::coroutine::done(((*this).address_));
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        libcc2rs::coroutine::resume(((*this).address_));
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        libcc2rs::coroutine::destroy(((*this).address_));
    }
    pub unsafe fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_int_ref__promise_type> {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_int_ref__void__void__promise_type_);
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise(((*this).address_)))
                as *mut std_generator_int_ref__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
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
pub struct std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<std_generator_const_int_ref__promise_type>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let promise = (promise.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        return std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise((( (promise ) as *mut ::libc::c_void ) )) , ) ;
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let mut result : std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = <std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ >::default() ;
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        return libcc2rs::coroutine::done(((*this).address_));
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        libcc2rs::coroutine::resume(((*this).address_));
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        libcc2rs::coroutine::destroy(((*this).address_));
    }
    pub unsafe fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_const_int_ref__promise_type> {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise(((*this).address_)))
                as *mut std_generator_const_int_ref__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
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
pub struct std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_promise(
        promise: LvalueRef<std_generator_const_int_ref__int__promise_type>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let promise = (promise.as_ptr() as *mut std_generator_const_int_ref__int__promise_type);
        return std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( <*mut ::libc::c_void as libcc2rs::coroutine::Handle>::from_promise((( (promise ) as *mut ::libc::c_void ) )) , ) ;
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
            <std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
        return !(((*this).address_).is_null());
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
        libcc2rs::coroutine::destroy(((*this).address_));
    }
    pub unsafe fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_const_int_ref__int__promise_type> {
        let this = (this.as_ptr()
            as *const std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
        return LvalueRef::bind(
            &mut (*((libcc2rs::coroutine::promise(((*this).address_)))
                as *mut std_generator_const_int_ref__int__promise_type)),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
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
pub struct std_noop_coroutine_promise {
    __empty: u8,
}
pub static mut __cpp2rust_noop_promise_19: std::cell::LazyCell<std_noop_coroutine_promise> =
    std::cell::LazyCell::new(|| unsafe { <std_noop_coroutine_promise>::default() });
pub unsafe fn noop_coroutine_20() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_always {
    __empty: u8,
}
impl std_suspend_always {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_suspend_always);
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = (this.as_ptr() as *const std_suspend_always);
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_suspend_always);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
}
pub static mut __is_span_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ {
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            unsafe {
                return ((x) % (2));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__);
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
pub static mut empty_22: std::cell::LazyCell<std_ranges_empty_view_std_tuple___> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_empty_view_std_tuple___>::default() });
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ , pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { pub unsafe fn operator_call_2_class_std_generator_int_ ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ , r_: RvalueRef<std_generator_int__void__void_ >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ ); let r_ = (r_.as_ptr() as *mut std_generator_int__void__void_ ); { temporary!(__tmp_0: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_generator_int__const_class__lambda_at_std_generator_cpp_100_47__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___,
        r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_);
        let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        {
            temporary!(__tmp_1: std_ranges_views__Take = ZeroInitialization::zero_init());
            std_ranges_views__Take :: operator_call_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___long ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = <std_ranges_views__Take >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , ( ( * this ) . _M_arg as i64 ) , )
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{
    __empty: u8,
}
pub unsafe fn operator_bitor_25(
    __return: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__,
    r_: RvalueRef<std_generator_int__void__void_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ >,
) {
    let r_ = (r_.as_ptr() as *mut std_generator_int__void__void_);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ :: operator_call_2_class_std_generator_int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_26(
    __return: *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___,
    r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) {
    let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
    let self__ =
        (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_);
    std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub unsafe fn operator_call_1_class__lambda_at_std_generator_cpp_100_47_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_);
        let args_ = (args_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__CachedPosition_std_generator_int__void__void__ {
    __empty: u8,
}
impl std_ranges___detail__CachedPosition_std_generator_int__void__void__ {
    pub unsafe fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_ranges___detail__CachedPosition_std_generator_int__void__void__);
        return false;
    }
    pub unsafe fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_generator_int__Iterator,
        _a0: LvalueRef<Const<std_generator_int__void__void_>>,
    ) {
        let this = (this.as_ptr()
            as *const std_ranges___detail__CachedPosition_std_generator_int__void__void__);
        let _a0 = (_a0.as_ptr() as *const std_generator_int__void__void_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        unreachable!();
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _M_set(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_generator_int__void__void_>>,
        _a1: LvalueRef<Const<std_generator_int__Iterator>>,
    ) {
        let this = (this.as_ptr()
            as *const std_ranges___detail__CachedPosition_std_generator_int__void__void__);
        let _a0 = (_a0.as_ptr() as *const std_generator_int__void__void_);
        let _a1 = (_a1.as_ptr() as *const std_generator_int__Iterator);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ {
    __empty: u8,
}
pub unsafe fn operator_eq_27(
    x_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel );
    return std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel::__equal ( LvalueRef::bind(&raw const ( * y_ ) ) , LvalueRef ::bind ( x_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel {
    _M_end: std_default_sentinel_t,
}
impl std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel {
    unsafe fn __equal(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel );
        let i_ = (i_.as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
        return ({
            let _i: *const std_generator_int__Iterator = &(*i_)._M_current;
            operator_eq_17(LvalueRef::bind(_i), (*this)._M_end)
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut parent_: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__,
    ) {
        (&raw mut (*this)._M_end).write(
            std_ranges___access__End::operator_call_2_class_std_generator_int__ref(
                LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_7))),
                LvalueRef::bind(&mut (*parent_)._M_base),
            ),
        );
    }
}
impl Default
    for std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
{
    fn default() -> Self {
        unsafe {
            std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel { _M_end : <std_default_sentinel_t >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
struct std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator { pub __base : std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ , pub _M_current : std_generator_int__Iterator , _M_parent : *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__>
    for std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator
{
    unsafe fn upcast(
        __p: *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    ) -> *mut std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ {
        (base_ptr!(__p, __base)
            as *mut std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__)
    }
}
impl
    Downcast<
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    > for std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__
{
    unsafe fn downcast(__p: *mut std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ ) -> *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator{
        (derived_ptr!(__p, std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator, __base) as *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator )
    }
}
impl std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator {
    unsafe fn _S_iter_concept() -> InputIteratorTag {
        {
            {
                return InputIteratorTag;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut parent_: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__,
        current_: ParameterObject<std_generator_int__Iterator>,
    ) {
        let current_ = (current_.as_ptr() as *mut std_generator_int__Iterator);
        (&raw mut (*this).__base).write(
            <std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__>::default(),
        );
        std_generator_int__Iterator::constructor_2(
            &raw mut (*this)._M_current,
            RvalueRef::bind(current_),
        );
        (&raw mut (*this)._M_parent).write(parent_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
        return RvalueRef::bind(
            &mut (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                &raw const (*this)._M_current,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    > {
        let this = (this.as_ptr() as *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
        {
            temporary!(__tmp_3: std_generator_int__Iterator = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std_generator_int__Iterator = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_2,
                    ({
                        temporary!(
                            __tmp_3,
                            std_generator_int__Iterator::constructor_2(
                                &raw mut __tmp_3,
                                RvalueRef::bind(
                                    &mut (*((std_generator_int__Iterator::operator_inc_5(
                                        LvalueRef::bind(&raw mut (*this)._M_current),
                                    ))
                                    .as_ptr()
                                        as *mut std_generator_int__Iterator))
                                )
                            )
                        );
                        let _last_: std_default_sentinel_t =
                            std_ranges___access__End::operator_call_2_class_std_generator_int__ref(
                                LvalueRef::bind(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut end_7,
                                    )),
                                ),
                                LvalueRef::bind(&mut (*(*this)._M_parent)._M_base),
                            );
                        let _pred_: *mut FnPtr<fn(i32 ,) -> i32 >  = ref_28 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ) , ) ;
                        std_ranges___find_if_fn :: operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_18)) ) , &raw mut __tmp_2 , ParameterObject::bind(& mut __tmp_3) , _last_ , _pred_ , <std_identity >::default() , )
                    })
                );
                assign!((*this)._M_current = RvalueRef(__tmp_2))
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator );
        (&raw mut (*this).__base).write((*_a0).__base);
        std_generator_int__Iterator::constructor_2(
            &raw mut (*this)._M_current,
            RvalueRef::bind(&mut (*_a0)._M_current),
        );
        (&raw mut (*this)._M_parent).write((*_a0)._M_parent);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ { pub __base : std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ , pub _M_base : std_generator_int__void__void_ , _M_pred : std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_generator_int__void__void__ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___> for std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ ) -> *mut std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ) } }
impl Downcast<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__> for std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ) -> *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__  { (derived_ptr!(__p, std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__, __base) as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ ) } }
impl std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base_: ParameterObject<std_generator_int__void__void_>,
        mut pred_: FnPtr<fn(i32) -> i32>,
    ) {
        let base_ = (base_.as_ptr() as *mut std_generator_int__void__void_);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >::default() );
        std_generator_int__void__void_::constructor_2(
            &raw mut (*this)._M_base,
            RvalueRef::bind(base_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this)._M_base));
            }
        });
        std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__::constructor_3(
            &raw mut (*this)._M_pred,
            RvalueRef::bind(&mut pred_),
        );
        (&raw mut (*this)._M_cached_begin).write(
            <std_ranges___detail__CachedPosition_std_generator_int__void__void__>::default(),
        );
    }
    pub unsafe fn begin(
        this: LvalueRef<Self>,
        __return: *mut std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    ) {
        let this = (this.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        if std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_has_value(
            LvalueRef::bind(&raw const (*this)._M_cached_begin),
        ) {
            {
                temporary!(__tmp_4: std_generator_int__Iterator = ZeroInitialization::zero_init());
                std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_2(__return, this , ParameterObject::bind(temporary!(__tmp_4, ( { let _arg0: *const std_generator_int__void__void_  = & ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_4 , LvalueRef ::bind ( _arg0 ) , ) } ) )) )
            };
            return;
        }
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        object!(it_, (std_generator_int__Iterator), |it_| {
            temporary!(__tmp_5: std_generator_int__Iterator = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_5,
                    std_ranges___access__Begin::operator_call_2_class_std_generator_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_6))
                        ),
                        &raw mut __tmp_5,
                        LvalueRef::bind(&mut (*this)._M_base),
                    )
                );
                let _last_: std_default_sentinel_t =
                    std_ranges___access__End::operator_call_2_class_std_generator_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_7)),
                        ),
                        LvalueRef::bind(&mut (*this)._M_base),
                    );
                let _pred_: *mut FnPtr<fn(i32 ,) -> i32 >  = ref_28 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ) , ) ;
                std_ranges___find_if_fn :: operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_18)) ) , it_ , ParameterObject::bind(& mut __tmp_5) , _last_ , _pred_ , <std_identity >::default() , )
            })
        });
        ({
            let _arg0: *const std_generator_int__void__void_ = &(*this)._M_base;
            std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_set(
                LvalueRef::bind(&raw const (*this)._M_cached_begin),
                LvalueRef::bind(_arg0),
                LvalueRef::bind(&it_),
            )
        });
        {
            temporary!(__tmp_6: std_generator_int__Iterator = ZeroInitialization::zero_init());
            std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_2(__return, this , ParameterObject::bind(temporary!(__tmp_6, std_generator_int__Iterator::constructor_2(&raw mut __tmp_6, RvalueRef::bind(& mut it_ )) )) )
        };
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Self>,
    ) -> std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
    {
        let this = (this.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        {
            return {
                let mut __v: std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel  = ZeroInitialization::zero_init();
                std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel::constructor_2(&raw mut __v, this ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        (&raw mut (*this).__base).write((*_a0).__base);
        std_generator_int__void__void_::constructor_2(
            &raw mut (*this)._M_base,
            RvalueRef::bind(&mut (*_a0)._M_base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this)._M_base));
            }
        });
        (&raw mut (*this)._M_pred).write((*_a0)._M_pred.clone());
        (&raw mut (*this)._M_cached_begin).write((*_a0)._M_cached_begin);
    }
}
pub static mut _S_arity_29: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Filter {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>
    for std_ranges_views__Filter
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Filter,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_)
    }
}
impl Downcast<std_ranges_views__Filter>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
    ) -> *mut std_ranges_views__Filter {
        (derived_ptr!(__p, std_ranges_views__Filter, __base) as *mut std_ranges_views__Filter)
    }
}
impl std_ranges_views__Filter {
    pub unsafe fn operator_call_1_class_std_generator_int__const_class__lambda_at_std_generator_cpp_100_47__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__,
        r_: RvalueRef<std_generator_int__void__void_>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Filter);
        let r_ = (r_.as_ptr() as *mut std_generator_int__void__void_);
        let p_ = (p_.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        {
            temporary!(__tmp_7: std_generator_int__void__void_ = ZeroInitialization::zero_init());
            std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_7, std_generator_int__void__void_::constructor_2(&raw mut __tmp_7, RvalueRef::bind(r_ )) )) , ( * p_ ) .copy_from() )
        };
        return;
    }
}
pub static mut filter_31: std::cell::LazyCell<std_ranges_views__Filter> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Filter>::default() });
pub unsafe fn operator_eq_32(
    y_: LvalueRef<Const<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >>,
    x_: LvalueRef<Const<std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ >>,
) -> bool {
    let y_ = (y_.as_ptr() as *const std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ );
    let x_ = (x_.as_ptr() as *const std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ );
    return ( ( ( std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::count ( LvalueRef::bind(&raw const ( * y_ ) ) , ) ) == ( 0_i64 ) ) ) || ( ( { let _x_: *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator  = ((std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::base_5 ( LvalueRef::bind(&raw const ( * y_ ) ) , ) ).as_ptr() as *const std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator ) ; operator_eq_27 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & ( * x_ ) . _M_end ) , ) } ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_
{
    _M_end:
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel,
}
impl std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut end_: std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel , ) { (&raw mut (*this)._M_end).write(end_ ); } }
impl Default for std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { _M_end : <std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { pub __base : std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ , pub _M_base : std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ , _M_count : i64 , }
impl Upcast<std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____> for std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { unsafe fn upcast(__p: *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ) -> *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ ) } }
impl Downcast<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___> for std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ ) -> *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___  { (derived_ptr!(__p, std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___, __base) as *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ) } }
impl std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >, mut count_: i64 , ) { let base_ = (base_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ >::default() ); std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this)._M_base));
 } }); (&raw mut (*this)._M_count).write(count_ ); } pub unsafe fn begin_5 ( this: LvalueRef<Self> , __return: *mut std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , ) { let this = (this.as_ptr() as *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ); { { temporary!(__tmp_8: std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator = ZeroInitialization::zero_init());std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_8, std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_6)) ) , &raw mut __tmp_8 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) , ( * this ) . _M_count ) } ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { let this = (this.as_ptr() as *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ); { return { let mut __v: std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_  = ZeroInitialization::zero_init(); std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_::constructor_2(&raw mut __v, std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_7)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this)._M_base));
 } }); (&raw mut (*this)._M_count).write(( * _a0 ) . _M_count ); } }
pub static mut __is_empty_view_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_repeat_view_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>
    for std_ranges_views__Take
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Take,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_)
    }
}
impl Downcast<std_ranges_views__Take>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
    ) -> *mut std_ranges_views__Take {
        (derived_ptr!(__p, std_ranges_views__Take, __base) as *mut std_ranges_views__Take)
    }
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___long(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___,
        r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
        mut n_: i64,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Take);
        let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ );
        {
            {
                {
                    {
                        temporary!(__tmp_9: std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ = ZeroInitialization::zero_init());
                        std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_9, std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(&raw mut __tmp_9, RvalueRef::bind(r_ )) )) , n_ )
                    };
                    return;
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_39: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
pub static mut elements_40: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_41: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub static mut adjacent_42: std::cell::LazyCell<std_ranges_views__Adjacent_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Adjacent_2_>::default() });
pub static mut adjacent_transform_43: std::cell::LazyCell<std_ranges_views__AdjacentTransform_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__AdjacentTransform_2_>::default() });
pub unsafe fn operator_eq_17(
    i: LvalueRef<Const<std_generator_int__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = (i.as_ptr() as *const std_generator_int__Iterator);
    return std_coroutine_handle_std_generator_int__void__void__promise_type_::done(
        LvalueRef::bind(&raw const (*i).handle_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_int__Iterator {
    handle_: std_coroutine_handle_std_generator_int__void__void__promise_type_,
}
impl std_generator_int__Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        (&raw mut (*this).handle_).write(handle);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<std_generator_int__Iterator>) {
        let other = (other.as_ptr() as *mut std_generator_int__Iterator);
        (&raw mut (*this).handle_).write({ temporary!(__tmp_10: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());( { temporary!(__tmp_10 = <std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() ); exchange_44 ( LvalueRef ::bind ( & mut ( * other ) . handle_ ) , RvalueRef ::bind ( & mut __tmp_10 ) , ) } ) } );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_generator_int__Iterator);
        return RvalueRef ::bind ( & mut ( * std___generator_promise_int_refref_::value ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ) , ) ) ) ;
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_generator_int__Iterator> {
        let this = (this.as_ptr() as *mut std_generator_int__Iterator);
        std___generator_promise_int_refref_::resume ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut std_generator_int__Iterator);
        std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
    }
}
impl MoveAssignable for std_generator_int__Iterator {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_generator_int__Iterator>,
    ) -> LvalueRef<std_generator_int__Iterator> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int__Iterator);
        let other = (other.as_ptr() as *mut std_generator_int__Iterator);
        {
            temporary!(__tmp_11: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
            (*this).handle_ = ({
                temporary!(__tmp_11 = <std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() );
                exchange_44(
                    LvalueRef::bind(&mut (*other).handle_),
                    RvalueRef::bind(&mut __tmp_11),
                )
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_generator_int__promise_type_Copy {
    pub value: i32,
}
impl std_generator_int__promise_type_Copy {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_generator_int__promise_type_Copy);
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int__promise_type_Copy);
        std___generator_promise_int_refref_::set_value ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ) , (& mut ( * this ) . value ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std_generator_int__promise_type_Copy);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_generator_int__promise_type_Nested_std_generator_int__void__void__ {
    pub generator: std_generator_int__void__void_,
}
impl std_generator_int__promise_type_Nested_std_generator_int__void__void__ {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_generator_int__promise_type_Nested_std_generator_int__void__void__);
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr()
            as *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__);
        let mut nested: std_coroutine_handle_std_generator_int__void__void__promise_type_ =
            std_generator_int__void__void_::handle(LvalueRef::bind(&raw const (*this).generator));
        ({
            let __object = &raw mut ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(&raw const nested ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ;
            let _parent: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) ;
            let _handle: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
            let _root: *mut std___generator_promise_int_refref_  = std___generator_promise_int_refref_::root ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ) , ) ;
            std___generator_promise_int_refref_::nest(
                LvalueRef::bind(__object),
                _parent,
                _handle,
                _root,
            )
        });
        return std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__);
        {
            temporary!(__tmp_12: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
            std___generator_promise_int_refref_::rethrow ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(& ( * (temporary!(__tmp_12 = std_generator_int__void__void_::handle ( LvalueRef::bind(&raw const ( * this ) . generator ) , ) ) ) ) ) , ) ).as_ptr() as *mut std_generator_int__promise_type ) ) . __base ) , )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_int__promise_type_Nested_std_generator_int__void__void__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__);
        std_generator_int__void__void_::constructor_2(
            &raw mut (*this).generator,
            RvalueRef::bind(&mut (*_a0).generator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).generator));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_int__promise_type {
    pub __base: std___generator_promise_int_refref_,
}
impl Upcast<std___generator_promise_int_refref_> for std_generator_int__promise_type {
    unsafe fn upcast(
        __p: *mut std_generator_int__promise_type,
    ) -> *mut std___generator_promise_int_refref_ {
        (base_ptr!(__p, __base) as *mut std___generator_promise_int_refref_)
    }
}
impl Downcast<std_generator_int__promise_type> for std___generator_promise_int_refref_ {
    unsafe fn downcast(
        __p: *mut std___generator_promise_int_refref_,
    ) -> *mut std_generator_int__promise_type {
        (derived_ptr!(__p, std_generator_int__promise_type, __base)
            as *mut std_generator_int__promise_type)
    }
}
impl std_generator_int__promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_int__void__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int__promise_type);
        let mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_ =
            std_coroutine_handle_std_generator_int__void__void__promise_type_::from_promise(
                LvalueRef::bind(&mut (*this)),
            );
        std___generator_promise_int_refref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_int__void__void_::constructor_3(__return, handle);
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int__promise_type);
        let value = (value.as_ptr() as *mut i32);
        std___generator_promise_int_refref_::set_value(
            LvalueRef::bind(&raw mut (*this).__base),
            (value),
        );
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_generator_int__promise_type_Copy {
        let this = (this.as_ptr() as *mut std_generator_int__promise_type);
        let value = (value.as_ptr() as *const i32);
        return std_generator_int__promise_type_Copy { value: (*value) };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_int_refref_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_generator_int__promise_type>) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_int__promise_type);
        std___generator_promise_int_refref_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn yield_value_4_int_void_void_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__,
        g: ParameterObject<
            std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__,
        >,
    ) {
        let g = (g.as_ptr() as *mut std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ );
        let this = (this.as_ptr() as *mut std_generator_int__promise_type);
        {
            std_generator_int__void__void_::constructor_2(
                &raw mut (*__return).generator,
                RvalueRef::bind((*g).range),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*__return).generator;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_int__void__void_ {
    pub __base: std_ranges_view_interface_std_generator_int__void__void__,
    handle_: std_coroutine_handle_std_generator_int__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_int__void__void__>
    for std_generator_int__void__void_
{
    unsafe fn upcast(
        __p: *mut std_generator_int__void__void_,
    ) -> *mut std_ranges_view_interface_std_generator_int__void__void__ {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_generator_int__void__void__)
    }
}
impl Downcast<std_generator_int__void__void_>
    for std_ranges_view_interface_std_generator_int__void__void__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_generator_int__void__void__,
    ) -> *mut std_generator_int__void__void_ {
        (derived_ptr!(__p, std_generator_int__void__void_, __base)
            as *mut std_generator_int__void__void_)
    }
}
impl std_generator_int__void__void_ {
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<std_generator_int__void__void_>) {
        let other = (other.as_ptr() as *mut std_generator_int__void__void_);
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_generator_int__void__void__>::default());
        (&raw mut (*this).handle_).write({ temporary!(__tmp_13: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());( { temporary!(__tmp_13 = <std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() ); exchange_44 ( LvalueRef ::bind ( & mut ( * other ) . handle_ ) , RvalueRef ::bind ( & mut __tmp_13 ) , ) } ) } );
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_int__void__void_>,
    ) -> LvalueRef<std_generator_int__void__void_> {
        let other = (other.as_ptr() as *mut std_generator_int__void__void_);
        let this = (this.as_ptr() as *mut std_generator_int__void__void_);
        swap(
            (&mut (*this).handle_).bind_lvalue(),
            (&mut (*other).handle_).bind_lvalue(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn begin(this: LvalueRef<Self>, __return: *mut std_generator_int__Iterator) {
        let this = (this.as_ptr() as *mut std_generator_int__void__void_);
        std_coroutine_handle_std_generator_int__void__void__promise_type_::resume(LvalueRef::bind(
            &raw const (*this).handle_,
        ));
        std_generator_int__Iterator::constructor_1(__return, (*this).handle_);
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_generator_int__void__void_);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0));
    }
    pub unsafe fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let this = (this.as_ptr() as *const std_generator_int__void__void_);
        return (*this).handle_;
    }
    unsafe fn constructor_3(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_generator_int__void__void__>::default());
        (&raw mut (*this).handle_).write(handle);
    }
}
impl Destructible for std_generator_int__void__void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int__void__void_);
        if std_coroutine_handle_std_generator_int__void__void__promise_type_::to_bool(
            LvalueRef::bind(&raw const (*this).handle_),
        ) {
            std_coroutine_handle_std_generator_int__void__void__promise_type_::destroy(
                LvalueRef::bind(&raw const (*this).handle_),
            );
        }
    }
}
impl MoveAssignable for std_generator_int__void__void_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_int__void__void_::constructor_2(RvalueRef::bind(
                (src.as_ptr() as *mut std_generator_int__void__void_)
            ))
        );
        std_generator_int__void__void_::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
pub unsafe fn operator_eq_45(
    i: LvalueRef<Const<std_generator_std_basic_string_char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = (i.as_ptr() as *const std_generator_std_basic_string_char___Iterator);
    return std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::done ( LvalueRef::bind(&raw const ( * i ) . handle_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_std_basic_string_char___Iterator { handle_ : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ , }
impl std_generator_std_basic_string_char___Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        (&raw mut (*this).handle_).write(handle);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *const std_generator_std_basic_string_char___Iterator);
        return RvalueRef ::bind ( & mut ( * std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::value ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_std_basic_string_char___promise_type ) ) . __base ) , ) ) ) ;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_std_basic_string_char___Iterator> {
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char___Iterator);
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::resume ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_std_basic_string_char___promise_type ) ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_std_basic_string_char___promise_type_Copy {
    pub value: Vec<libc::c_char>,
}
impl std_generator_std_basic_string_char___promise_type_Copy {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_generator_std_basic_string_char___promise_type_Copy);
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut handle : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char___promise_type_Copy);
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::set_value ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_std_basic_string_char___promise_type ) ) . __base ) , (& mut ( * this ) . value ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this =
            (this.as_ptr() as *const std_generator_std_basic_string_char___promise_type_Copy);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_std_basic_string_char___promise_type_Copy>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_std_basic_string_char___promise_type_Copy);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_std_basic_string_char___promise_type { pub __base : std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ , }
impl Upcast<std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_> for std_generator_std_basic_string_char___promise_type { unsafe fn upcast(__p: *mut std_generator_std_basic_string_char___promise_type ) -> *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_  { (base_ptr!(__p, __base) as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ) } }
impl Downcast<std_generator_std_basic_string_char___promise_type> for std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { unsafe fn downcast(__p: *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ) -> *mut std_generator_std_basic_string_char___promise_type  { (derived_ptr!(__p, std_generator_std_basic_string_char___promise_type, __base) as *mut std_generator_std_basic_string_char___promise_type ) } }
impl std_generator_std_basic_string_char___promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char___promise_type);
        let mut handle : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ;
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::constructor_3(__return, handle ) ;
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: RvalueRef<Vec<libc::c_char>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char___promise_type);
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::set_value ( LvalueRef::bind(&raw mut ( * this ) . __base ) , (value ) , ) ;
        return <std_suspend_always>::default();
    }
    pub unsafe fn yield_value_3(
        this: LvalueRef<Self>,
        __return: *mut std_generator_std_basic_string_char___promise_type_Copy,
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char___promise_type);
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        __return.write(std_generator_std_basic_string_char___promise_type_Copy {
            value: (*value).clone(),
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_std_basic_string_char___promise_type>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_std_basic_string_char___promise_type);
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ { pub __base : std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ , handle_ : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ , }
impl Upcast<std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__> for std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ { unsafe fn upcast(__p: *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ ) -> *mut std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ ) } }
impl Downcast<std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_> for std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ ) -> *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_  { (derived_ptr!(__p, std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_, __base) as *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ ) } }
impl std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ {
    pub unsafe fn begin(
        this: LvalueRef<Self>,
        __return: *mut std_generator_std_basic_string_char___Iterator,
    ) {
        let this = (this.as_ptr() as *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ );
        std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ;
        std_generator_std_basic_string_char___Iterator::constructor_1(__return, (*this).handle_);
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ );
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0));
    }
    unsafe fn constructor_3(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ >::default() );
        (&raw mut (*this).handle_).write(handle);
    }
}
impl Destructible for std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ ); if std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_bool ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::destroy ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ;
} } }
pub unsafe fn operator_eq_46(
    i: LvalueRef<Const<std_generator_const_std_basic_string_char__ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = (i.as_ptr() as *const std_generator_const_std_basic_string_char__ref__Iterator);
    return std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::done ( LvalueRef::bind(&raw const ( * i ) . handle_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_const_std_basic_string_char__ref__Iterator { handle_ : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , }
impl std_generator_const_std_basic_string_char__ref__Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_,
    ) {
        (&raw mut (*this).handle_).write(handle);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            (this.as_ptr() as *const std_generator_const_std_basic_string_char__ref__Iterator);
        return LvalueRef ::bind ( & ( * std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::value ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type ) ) . __base ) , ) ) ) ;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_const_std_basic_string_char__ref__Iterator> {
        let this = (this.as_ptr() as *mut std_generator_const_std_basic_string_char__ref__Iterator);
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::resume ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type ) ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_const_std_basic_string_char__ref__promise_type_Copy {
    pub value: Vec<libc::c_char>,
}
impl std_generator_const_std_basic_string_char__ref__promise_type_Copy {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_std_basic_string_char__ref__promise_type_Copy>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_generator_const_std_basic_string_char__ref__promise_type_Copy);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_const_std_basic_string_char__ref__promise_type { pub __base : std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , }
impl Upcast<std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std_generator_const_std_basic_string_char__ref__promise_type { unsafe fn upcast(__p: *mut std_generator_const_std_basic_string_char__ref__promise_type ) -> *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (base_ptr!(__p, __base) as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Downcast<std_generator_const_std_basic_string_char__ref__promise_type> for std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn downcast(__p: *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std_generator_const_std_basic_string_char__ref__promise_type  { (derived_ptr!(__p, std_generator_const_std_basic_string_char__ref__promise_type, __base) as *mut std_generator_const_std_basic_string_char__ref__promise_type ) } }
impl std_generator_const_std_basic_string_char__ref__promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type);
        let mut handle : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ = std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ;
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::constructor_3(__return, handle ) ;
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type);
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::set_value ( LvalueRef::bind(&raw mut ( * this ) . __base ) , (value ) , ) ;
        return <std_suspend_always>::default();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_std_basic_string_char__ref__promise_type>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type);
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { pub __base : std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ , handle_ : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , }
impl Upcast<std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__> for std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { unsafe fn upcast(__p: *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ ) -> *mut std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ ) } }
impl Downcast<std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_> for std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ ) -> *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_  { (derived_ptr!(__p, std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_, __base) as *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ ) } }
impl std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { pub unsafe fn begin ( this: LvalueRef<Self> , __return: *mut std_generator_const_std_basic_string_char__ref__Iterator , ) { let this = (this.as_ptr() as *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ ); std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::resume ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ;
std_generator_const_std_basic_string_char__ref__Iterator::constructor_1(__return, ( * this ) . handle_ ) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , ) -> std_default_sentinel_t { let this = (this.as_ptr() as *const std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ ); return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0)) ;
} unsafe fn constructor_3(this: *mut Self, mut handle: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ >::default() ); (&raw mut (*this).handle_).write(handle ); } }
impl Destructible for std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ ); if std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_bool ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::destroy ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ;
} } }
pub unsafe fn operator_eq_47(
    i: LvalueRef<Const<std_generator_int_ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = (i.as_ptr() as *const std_generator_int_ref__Iterator);
    return std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::done(
        LvalueRef::bind(&raw const (*i).handle_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_int_ref__Iterator {
    handle_: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
}
impl std_generator_int_ref__Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) {
        (&raw mut (*this).handle_).write(handle);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_generator_int_ref__Iterator);
        return LvalueRef ::bind ( & mut ( * std___generator_promise_int_ref_::value ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_int_ref__promise_type ) ) . __base ) , ) ) ) ;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_int_ref__Iterator> {
        let this = (this.as_ptr() as *mut std_generator_int_ref__Iterator);
        std___generator_promise_int_ref_::resume ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_int_ref__promise_type ) ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_generator_int_ref__promise_type_Copy {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_int_ref__promise_type {
    pub __base: std___generator_promise_int_ref_,
}
impl Upcast<std___generator_promise_int_ref_> for std_generator_int_ref__promise_type {
    unsafe fn upcast(
        __p: *mut std_generator_int_ref__promise_type,
    ) -> *mut std___generator_promise_int_ref_ {
        (base_ptr!(__p, __base) as *mut std___generator_promise_int_ref_)
    }
}
impl Downcast<std_generator_int_ref__promise_type> for std___generator_promise_int_ref_ {
    unsafe fn downcast(
        __p: *mut std___generator_promise_int_ref_,
    ) -> *mut std_generator_int_ref__promise_type {
        (derived_ptr!(__p, std_generator_int_ref__promise_type, __base)
            as *mut std_generator_int_ref__promise_type)
    }
}
impl std_generator_int_ref__promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_int_ref__void__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int_ref__promise_type);
        let mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ =
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_promise(
                LvalueRef::bind(&mut (*this)),
            );
        std___generator_promise_int_ref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_int_ref__void__void_::constructor_3(__return, handle);
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<i32>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int_ref__promise_type);
        let value = (value.as_ptr() as *mut i32);
        std___generator_promise_int_ref_::set_value(
            LvalueRef::bind(&raw mut (*this).__base),
            (value),
        );
        return <std_suspend_always>::default();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_int_ref_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_int_ref__promise_type>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_int_ref__promise_type);
        std___generator_promise_int_ref_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_int_ref__void__void_ {
    pub __base: std_ranges_view_interface_std_generator_int_ref__void__void__,
    handle_: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_int_ref__void__void__>
    for std_generator_int_ref__void__void_
{
    unsafe fn upcast(
        __p: *mut std_generator_int_ref__void__void_,
    ) -> *mut std_ranges_view_interface_std_generator_int_ref__void__void__ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_generator_int_ref__void__void__)
    }
}
impl Downcast<std_generator_int_ref__void__void_>
    for std_ranges_view_interface_std_generator_int_ref__void__void__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_generator_int_ref__void__void__,
    ) -> *mut std_generator_int_ref__void__void_ {
        (derived_ptr!(__p, std_generator_int_ref__void__void_, __base)
            as *mut std_generator_int_ref__void__void_)
    }
}
impl std_generator_int_ref__void__void_ {
    pub unsafe fn begin(this: LvalueRef<Self>, __return: *mut std_generator_int_ref__Iterator) {
        let this = (this.as_ptr() as *mut std_generator_int_ref__void__void_);
        std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::resume(
            LvalueRef::bind(&raw const (*this).handle_),
        );
        std_generator_int_ref__Iterator::constructor_1(__return, (*this).handle_);
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_generator_int_ref__void__void_);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0));
    }
    unsafe fn constructor_3(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) {
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_generator_int_ref__void__void__>::default());
        (&raw mut (*this).handle_).write(handle);
    }
}
impl Destructible for std_generator_int_ref__void__void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_int_ref__void__void_);
        if std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_bool(
            LvalueRef::bind(&raw const (*this).handle_),
        ) {
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::destroy(
                LvalueRef::bind(&raw const (*this).handle_),
            );
        }
    }
}
pub unsafe fn operator_eq_48(
    i: LvalueRef<Const<std_generator_const_int_ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = (i.as_ptr() as *const std_generator_const_int_ref__Iterator);
    return std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::done(
        LvalueRef::bind(&raw const (*i).handle_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_const_int_ref__Iterator {
    handle_: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
}
impl std_generator_const_int_ref__Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) {
        (&raw mut (*this).handle_).write(handle);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__Iterator);
        return LvalueRef ::bind ( & ( * std___generator_promise_const_int_ref_::value ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ) , ) ) ) ;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_const_int_ref__Iterator> {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__Iterator);
        std___generator_promise_const_int_ref_::resume ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const ( * this ) . handle_ ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_generator_const_int_ref__promise_type_Copy {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__
{
    pub generator: std_generator_const_int_ref__int__void_,
}
impl std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ );
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ );
        let mut nested: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
            std_generator_const_int_ref__int__void_::handle(LvalueRef::bind(
                &raw const (*this).generator,
            ));
        ({
            let __object = &raw mut ( * ((std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise ( LvalueRef::bind(&raw const nested ) , ) ).as_ptr() as *mut std_generator_const_int_ref__int__promise_type ) ) . __base ;
            let _parent: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) ;
            let _handle: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
            let _root: *mut std___generator_promise_const_int_ref_  = std___generator_promise_const_int_ref_::root ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ) , ) ;
            std___generator_promise_const_int_ref_::nest(
                LvalueRef::bind(__object),
                _parent,
                _handle,
                _root,
            )
        });
        return std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ );
        {
            temporary!(__tmp_14: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ = ZeroInitialization::zero_init());
            std___generator_promise_const_int_ref_::rethrow ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise ( LvalueRef::bind(& ( * (temporary!(__tmp_14 = std_generator_const_int_ref__int__void_::handle ( LvalueRef::bind(&raw const ( * this ) . generator ) , ) ) ) ) ) , ) ).as_ptr() as *mut std_generator_const_int_ref__int__promise_type ) ) . __base ) , )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ );
        std_generator_const_int_ref__int__void_::constructor_2(
            &raw mut (*this).generator,
            RvalueRef::bind(&mut (*_a0).generator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).generator));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__
{
    pub generator: std_generator_const_int_ref__void__void_,
}
impl std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ );
        return false;
    }
    pub unsafe fn await_suspend(
        this: LvalueRef<Self>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ );
        let mut nested : std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = std_generator_const_int_ref__void__void_::handle ( LvalueRef::bind(&raw const ( * this ) . generator ) , ) ;
        ({
            let __object = &raw mut ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const nested ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ;
            let _parent: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) ;
            let _handle: std_coroutine_handle_void_  = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
            let _root: *mut std___generator_promise_const_int_ref_  = std___generator_promise_const_int_ref_::root ( LvalueRef::bind(&raw mut ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ) , ) ;
            std___generator_promise_const_int_ref_::nest(
                LvalueRef::bind(__object),
                _parent,
                _handle,
                _root,
            )
        });
        return std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const nested ) , ) ;
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ );
        {
            temporary!(__tmp_15: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());
            std___generator_promise_const_int_ref_::rethrow ( LvalueRef::bind(&raw const ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(& ( * (temporary!(__tmp_15 = std_generator_const_int_ref__void__void_::handle ( LvalueRef::bind(&raw const ( * this ) . generator ) , ) ) ) ) ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ) , )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ );
        std_generator_const_int_ref__void__void_::constructor_2(
            &raw mut (*this).generator,
            RvalueRef::bind(&mut (*_a0).generator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).generator));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_const_int_ref__promise_type {
    pub __base: std___generator_promise_const_int_ref_,
}
impl Upcast<std___generator_promise_const_int_ref_> for std_generator_const_int_ref__promise_type {
    unsafe fn upcast(
        __p: *mut std_generator_const_int_ref__promise_type,
    ) -> *mut std___generator_promise_const_int_ref_ {
        (base_ptr!(__p, __base) as *mut std___generator_promise_const_int_ref_)
    }
}
impl Downcast<std_generator_const_int_ref__promise_type>
    for std___generator_promise_const_int_ref_
{
    unsafe fn downcast(
        __p: *mut std___generator_promise_const_int_ref_,
    ) -> *mut std_generator_const_int_ref__promise_type {
        (derived_ptr!(__p, std_generator_const_int_ref__promise_type, __base)
            as *mut std_generator_const_int_ref__promise_type)
    }
}
impl std_generator_const_int_ref__promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_int_ref__void__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        let mut handle : std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_promise ( LvalueRef ::bind ( & mut ( * this ) ) , ) ;
        std___generator_promise_const_int_ref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_const_int_ref__void__void_::constructor_3(__return, handle);
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        let value = (value.as_ptr() as *const i32);
        std___generator_promise_const_int_ref_::set_value(
            LvalueRef::bind(&raw mut (*this).__base),
            (value),
        );
        return <std_suspend_always>::default();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_const_int_ref_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        std___generator_promise_const_int_ref_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn yield_value_4_const_int_ref_void_void_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__,
        g : ParameterObject<std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ >,
    ) {
        let g = (g.as_ptr() as *mut std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ );
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        {
            std_generator_const_int_ref__void__void_::constructor_2(
                &raw mut (*__return).generator,
                RvalueRef::bind((*g).range),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*__return).generator;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        };
        return;
    }
    pub unsafe fn yield_value_6_class_std_vector_int__ref_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__,
        r : ParameterObject<std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ >,
    ) {
        let r = (r.as_ptr() as *mut std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ );
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__promise_type);
        {
            temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                ({
                    temporary!(
                        __tmp_16,
                        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut begin_6
                                ))
                            ),
                            &raw mut __tmp_16,
                            LvalueRef::bind((*r).range),
                        )
                    );
                    temporary!(
                        __tmp_17,
                        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_7))
                            ),
                            &raw mut __tmp_17,
                            LvalueRef::bind((*r).range),
                        )
                    );
                    std_generator_const_int_ref__promise_type::elements_8_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( &raw mut (*__return).generator , ParameterObject::bind(& mut __tmp_16) , ParameterObject::bind(& mut __tmp_17) , )
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = &raw mut (*__return).generator;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                    }
                });
            }
        };
        return;
    }
    unsafe fn elements_8_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        __return: *mut std_generator_const_int_ref__int__void_,
        i: ParameterObject<RandomAccessIterator<i32>>,
        s: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let i = (i.as_ptr() as *mut RandomAccessIterator<i32>);
        let s = (s.as_ptr() as *mut RandomAccessIterator<i32>);
        let i = {
            let __p: *mut RandomAccessIterator<i32> =
                Box::leak(Box::new(<RandomAccessIterator<i32>>::zero_init()));
            Constructor::construct((__p), ((i).bind_rvalue(),));
            __p
        };
        let s = {
            let __p: *mut RandomAccessIterator<i32> =
                Box::leak(Box::new(<RandomAccessIterator<i32>>::zero_init()));
            Constructor::construct((__p), ((s).bind_rvalue(),));
            __p
        };
        let __promise = {
            let __p: *mut std_generator_const_int_ref__int__promise_type = Box::leak(Box::new(
                <std_generator_const_int_ref__int__promise_type>::zero_init(),
            ));
            std_generator_const_int_ref__int__promise_type::constructor_1(__p);
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
        std_generator_const_int_ref__int__promise_type::get_return_object(
            LvalueRef::bind(&raw mut (*__promise)),
            __return,
        );
        ::libcc2rs::coroutine::start(&__frame, {
            async move {
                unsafe {
                    let _owned_s = ::libcc2rs::coroutine::OnDrop::new({
                        move || unsafe {
                            {
                                let __p = s;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    });
                    let _owned_i = ::libcc2rs::coroutine::OnDrop::new({
                        move || unsafe {
                            {
                                let __p = i;
                                if !__p.is_null() {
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
                        temporary!(__tmp_18: std_suspend_always = ZeroInitialization::zero_init());
                        {
                            let __awaiter_0: *mut std_suspend_always = temporary!(
                                __tmp_18 = std___generator_promise_const_int_ref_::initial_suspend(
                                    LvalueRef::bind(&raw const (*__promise).__base),
                                )
                            );
                            if !(std_suspend_always::await_ready(LvalueRef::bind(
                                &raw const (*__awaiter_0),
                            ))) {
                                let __await_suspend = {
                                    move || unsafe {
                                        {
                                            temporary!(__tmp_19: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ = ZeroInitialization::zero_init());
                                            std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            std_suspend_always::await_resume(LvalueRef::bind(
                                &raw const (*__awaiter_0),
                            ))
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { 'loop_: while NotEqualComparable::is_not_equal((i ).bind_lvalue_const(), (s ).bind_lvalue_const()) { 'for_body: { { temporary!(__tmp_20: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_1: *mut std_suspend_always  = temporary!(__tmp_20 = std_generator_const_int_ref__int__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((i ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_21: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_1 ) ) , ) } } ;
} PrefixIncrement::prefix_increment((i ).bind_lvalue()).as_ptr() ;
} } std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                            std___generator_promise_const_int_ref_::unhandled_exception(
                                LvalueRef::bind(&raw mut (*__promise).__base),
                            );
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_22: std___generator_promise_const_int_ref__Final = ZeroInitialization::zero_init());
                        {
                            let __awaiter_2: *mut std___generator_promise_const_int_ref__Final = temporary!(
                                __tmp_22 = std___generator_promise_const_int_ref_::final_suspend(
                                    LvalueRef::bind(&raw const (*__promise).__base),
                                )
                            );
                            if !(std___generator_promise_const_int_ref__Final::await_ready(
                                LvalueRef::bind(&raw const (*__awaiter_2)),
                            )) {
                                let __await_suspend = {
                                    move || unsafe {
                                        ::libcc2rs::coroutine::Resumption::Transfer({
                                            temporary!(__tmp_23: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                            std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_2 ) ) , std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                        })
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            std___generator_promise_const_int_ref__Final::await_resume(
                                LvalueRef::bind(&raw const (*__awaiter_2)),
                            )
                        }
                    };
                }
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_const_int_ref__void__void_ {
    pub __base: std_ranges_view_interface_std_generator_const_int_ref__void__void__,
    handle_: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_const_int_ref__void__void__>
    for std_generator_const_int_ref__void__void_
{
    unsafe fn upcast(
        __p: *mut std_generator_const_int_ref__void__void_,
    ) -> *mut std_ranges_view_interface_std_generator_const_int_ref__void__void__ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_generator_const_int_ref__void__void__)
    }
}
impl Downcast<std_generator_const_int_ref__void__void_>
    for std_ranges_view_interface_std_generator_const_int_ref__void__void__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_generator_const_int_ref__void__void__,
    ) -> *mut std_generator_const_int_ref__void__void_ {
        (derived_ptr!(__p, std_generator_const_int_ref__void__void_, __base)
            as *mut std_generator_const_int_ref__void__void_)
    }
}
impl std_generator_const_int_ref__void__void_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: RvalueRef<std_generator_const_int_ref__void__void_>,
    ) {
        let other = (other.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        (&raw mut (*this).__base).write(
            <std_ranges_view_interface_std_generator_const_int_ref__void__void__>::default(),
        );
        (&raw mut (*this).handle_).write({ temporary!(__tmp_24: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());( { temporary!(__tmp_24 = <std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ >::default() ); exchange_49 ( LvalueRef ::bind ( & mut ( * other ) . handle_ ) , RvalueRef ::bind ( & mut __tmp_24 ) , ) } ) } );
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_const_int_ref__void__void_>,
    ) -> LvalueRef<std_generator_const_int_ref__void__void_> {
        let other = (other.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        swap(
            (&mut (*this).handle_).bind_lvalue(),
            (&mut (*other).handle_).bind_lvalue(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn begin(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_int_ref__Iterator,
    ) {
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::resume(
            LvalueRef::bind(&raw const (*this).handle_),
        );
        std_generator_const_int_ref__Iterator::constructor_1(__return, (*this).handle_);
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__void__void_);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0));
    }
    pub unsafe fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__void__void_);
        return (*this).handle_;
    }
    unsafe fn constructor_3(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) {
        (&raw mut (*this).__base).write(
            <std_ranges_view_interface_std_generator_const_int_ref__void__void__>::default(),
        );
        (&raw mut (*this).handle_).write(handle);
    }
}
impl Destructible for std_generator_const_int_ref__void__void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__void__void_);
        if std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_bool(
            LvalueRef::bind(&raw const (*this).handle_),
        ) {
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::destroy(
                LvalueRef::bind(&raw const (*this).handle_),
            );
        }
    }
}
impl MoveAssignable for std_generator_const_int_ref__void__void_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_const_int_ref__void__void_::constructor_2(RvalueRef::bind(
                (src.as_ptr() as *mut std_generator_const_int_ref__void__void_)
            ))
        );
        std_generator_const_int_ref__void__void_::copy_assign(
            this,
            ParameterObject::bind(&raw mut __o),
        );
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
struct std_generator_const_int_ref__int__Iterator {
    handle_: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
}
impl std_generator_const_int_ref__int__Iterator {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_generator_const_int_ref__int__promise_type_Copy {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_generator_const_int_ref__int__promise_type {
    pub __base: std___generator_promise_const_int_ref_,
}
impl Upcast<std___generator_promise_const_int_ref_>
    for std_generator_const_int_ref__int__promise_type
{
    unsafe fn upcast(
        __p: *mut std_generator_const_int_ref__int__promise_type,
    ) -> *mut std___generator_promise_const_int_ref_ {
        (base_ptr!(__p, __base) as *mut std___generator_promise_const_int_ref_)
    }
}
impl Downcast<std_generator_const_int_ref__int__promise_type>
    for std___generator_promise_const_int_ref_
{
    unsafe fn downcast(
        __p: *mut std___generator_promise_const_int_ref_,
    ) -> *mut std_generator_const_int_ref__int__promise_type {
        (derived_ptr!(__p, std_generator_const_int_ref__int__promise_type, __base)
            as *mut std_generator_const_int_ref__int__promise_type)
    }
}
impl std_generator_const_int_ref__int__promise_type {
    pub unsafe fn get_return_object(
        this: LvalueRef<Self>,
        __return: *mut std_generator_const_int_ref__int__void_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__int__promise_type);
        let mut handle: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_promise(
                LvalueRef::bind(&mut (*this)),
            );
        std___generator_promise_const_int_ref_::start ( LvalueRef::bind(&raw mut ( * this ) . __base ) , std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(&raw const handle ) , ) , ) ;
        std_generator_const_int_ref__int__void_::constructor_3(__return, handle);
        return;
    }
    pub unsafe fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__int__promise_type);
        let value = (value.as_ptr() as *const i32);
        std___generator_promise_const_int_ref_::set_value(
            LvalueRef::bind(&raw mut (*this).__base),
            (value),
        );
        return <std_suspend_always>::default();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std___generator_promise_const_int_ref_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_generator_const_int_ref__int__promise_type>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_generator_const_int_ref__int__promise_type);
        std___generator_promise_const_int_ref_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_generator_const_int_ref__int__void_ {
    pub __base: std_ranges_view_interface_std_generator_const_int_ref__int__void__,
    handle_: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_const_int_ref__int__void__>
    for std_generator_const_int_ref__int__void_
{
    unsafe fn upcast(
        __p: *mut std_generator_const_int_ref__int__void_,
    ) -> *mut std_ranges_view_interface_std_generator_const_int_ref__int__void__ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_generator_const_int_ref__int__void__)
    }
}
impl Downcast<std_generator_const_int_ref__int__void_>
    for std_ranges_view_interface_std_generator_const_int_ref__int__void__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_generator_const_int_ref__int__void__,
    ) -> *mut std_generator_const_int_ref__int__void_ {
        (derived_ptr!(__p, std_generator_const_int_ref__int__void_, __base)
            as *mut std_generator_const_int_ref__int__void_)
    }
}
impl std_generator_const_int_ref__int__void_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: RvalueRef<std_generator_const_int_ref__int__void_>,
    ) {
        let other = (other.as_ptr() as *mut std_generator_const_int_ref__int__void_);
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_generator_const_int_ref__int__void__>::default());
        (&raw mut (*this).handle_).write({ temporary!(__tmp_25: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ = ZeroInitialization::zero_init());( { temporary!(__tmp_25 = <std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ >::default() ); exchange_50 ( LvalueRef ::bind ( & mut ( * other ) . handle_ ) , RvalueRef ::bind ( & mut __tmp_25 ) , ) } ) } );
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_const_int_ref__int__void_>,
    ) -> LvalueRef<std_generator_const_int_ref__int__void_> {
        let other = (other.as_ptr() as *mut std_generator_const_int_ref__int__void_);
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__int__void_);
        swap(
            (&mut (*this).handle_).bind_lvalue(),
            (&mut (*other).handle_).bind_lvalue(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let this = (this.as_ptr() as *const std_generator_const_int_ref__int__void_);
        return (*this).handle_;
    }
    unsafe fn constructor_3(
        this: *mut Self,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
    ) {
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_generator_const_int_ref__int__void__>::default());
        (&raw mut (*this).handle_).write(handle);
    }
}
impl Destructible for std_generator_const_int_ref__int__void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_generator_const_int_ref__int__void_);
        if std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_bool(
            LvalueRef::bind(&raw const (*this).handle_),
        ) {
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::destroy(
                LvalueRef::bind(&raw const (*this).handle_),
            );
        }
    }
}
impl MoveAssignable for std_generator_const_int_ref__int__void_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_const_int_ref__int__void_::constructor_2(RvalueRef::bind(
                (src.as_ptr() as *mut std_generator_const_int_ref__int__void_)
            ))
        );
        std_generator_const_int_ref__int__void_::copy_assign(
            this,
            ParameterObject::bind(&raw mut __o),
        );
        this
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___generator_promise_int_refref__Final {
    __empty: u8,
}
impl std___generator_promise_int_refref__Final {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref__Final);
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref__Final);
    }
    pub unsafe fn await_suspend_2_struct_std_generator_int__promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std___generator_promise_int_refref__Final);
        let promise: *mut std___generator_promise_int_refref_ =
            &mut (*((std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                LvalueRef::bind(&raw const handle),
            ))
            .as_ptr() as *mut std_generator_int__promise_type))
                .__base;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_26: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_26 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___generator_promise_int_refref_ {
    value_: *mut i32,
    root_: *mut std___generator_promise_int_refref_,
    top_: std_coroutine_handle_void_,
    parent_: std_coroutine_handle_void_,
    exception_: ExceptionPtr,
}
impl std___generator_promise_int_refref_ {
    pub unsafe fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(
        this: LvalueRef<Const<Self>>,
    ) -> std___generator_promise_int_refref__Final {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
        return <std___generator_promise_int_refref__Final>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_refref_);
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*this).parent_))) {
            ::libcc2rs::rethrow();
        }
        (*this).exception_ = libcc2rs::current_exception();
    }
    pub unsafe fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_refref_);
        (*this).top_ = handle;
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
        std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const (*this).top_));
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
        return (*this).value_;
    }
    pub unsafe fn nest(
        this: LvalueRef<Self>,
        mut parent: std_coroutine_handle_void_,
        mut handle: std_coroutine_handle_void_,
        mut root: *mut std___generator_promise_int_refref_,
    ) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_refref_);
        (*this).parent_ = parent;
        (*this).root_ = root;
        (*root).top_ = handle;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_refref_);
        if !((*this).exception_).is_null() {
            libcc2rs::rethrow_exception(((*this).exception_.clone()));
        }
    }
    pub unsafe fn root(this: LvalueRef<Self>) -> *mut std___generator_promise_int_refref_ {
        let this = (this.as_ptr() as *mut std___generator_promise_int_refref_);
        return if !((*this).root_).is_null() {
            (*this).root_
        } else {
            this
        };
    }
    pub unsafe fn set_value(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_refref_);
        (*std___generator_promise_int_refref_::root(LvalueRef::bind(this))).value_ = value;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std___generator_promise_int_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___generator_promise_int_refref_);
        (&raw mut (*this).value_).write((*_a0).value_);
        (&raw mut (*this).root_).write((*_a0).root_);
        (&raw mut (*this).top_).write((*_a0).top_);
        (&raw mut (*this).parent_).write((*_a0).parent_);
        (&raw mut (*this).exception_).write(::std::mem::take((&mut (*_a0).exception_)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).root_).write(std::ptr::null_mut());
        (&raw mut (*this).top_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).parent_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___generator_promise_std_basic_string_char__refref__Final {
    __empty: u8,
}
impl std___generator_promise_std_basic_string_char__refref__Final {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std___generator_promise_std_basic_string_char__refref__Final);
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this =
            (this.as_ptr() as *const std___generator_promise_std_basic_string_char__refref__Final);
    }
    pub unsafe fn await_suspend_2_struct_std_generator_class_std_basic_string_char____promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *const std___generator_promise_std_basic_string_char__refref__Final);
        let promise : *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ = & mut ( * ((std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_std_basic_string_char___promise_type ) ) . __base ;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_27: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_27 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { value_ : *mut Vec<libc::c_char> , root_ : *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ , top_ : std_coroutine_handle_void_ , parent_ : std_coroutine_handle_void_ , exception_ : ExceptionPtr , }
impl std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { pub unsafe fn initial_suspend ( this: LvalueRef<Const<Self>> , ) -> std_suspend_always { let this = (this.as_ptr() as *const std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); return <std_suspend_always >::default() ;
} pub unsafe fn final_suspend ( this: LvalueRef<Const<Self>> , ) -> std___generator_promise_std_basic_string_char__refref__Final { let this = (this.as_ptr() as *const std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); return <std___generator_promise_std_basic_string_char__refref__Final >::default() ;
} pub unsafe fn return_void ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); } pub unsafe fn unhandled_exception ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); if ! ( std_coroutine_handle_void_::to_bool ( LvalueRef::bind(&raw const ( * this ) . parent_ ) , ) ) { ::libcc2rs::rethrow() ;
} ( * this ) . exception_ = libcc2rs::current_exception() ;
} pub unsafe fn start ( this: LvalueRef<Self> , mut handle : std_coroutine_handle_void_ , ) { let this = (this.as_ptr() as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); ( * this ) . top_ = handle ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); std_coroutine_handle_void_::resume ( LvalueRef::bind(&raw const ( * this ) . top_ ) , ) ;
} pub unsafe fn value ( this: LvalueRef<Const<Self>> , ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *const std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); return ( * this ) . value_ ;
} pub unsafe fn root ( this: LvalueRef<Self> , ) -> *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { let this = (this.as_ptr() as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); return if ! ( ( * this ) . root_ ).is_null() { ( * this ) . root_ } else { this } ;
} pub unsafe fn set_value ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); ( * std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::root ( LvalueRef::bind(this ) , ) ) . value_ = value ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ ); (&raw mut (*this).value_).write(( * _a0 ) . value_ ); (&raw mut (*this).root_).write(( * _a0 ) . root_ ); (&raw mut (*this).top_).write(( * _a0 ) . top_ ); (&raw mut (*this).parent_).write(( * _a0 ) . parent_ ); (&raw mut (*this).exception_).write(::std::mem::take((&mut ( * _a0 ) . exception_ )) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).value_).write(std::ptr::null_mut() ); (&raw mut (*this).root_).write(std::ptr::null_mut() ); (&raw mut (*this).top_).write(<std_coroutine_handle_void_ >::default() ); (&raw mut (*this).parent_).write(<std_coroutine_handle_void_ >::default() ); (&raw mut (*this).exception_).write(ExceptionPtr::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___generator_promise_const_std_basic_string_char__ref__Final {
    __empty: u8,
}
impl std___generator_promise_const_std_basic_string_char__ref__Final {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std___generator_promise_const_std_basic_string_char__ref__Final);
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr()
            as *const std___generator_promise_const_std_basic_string_char__ref__Final);
    }
    pub unsafe fn await_suspend_2_struct_std_generator_const_class_std_basic_string_char__ref__promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std___generator_promise_const_std_basic_string_char__ref__Final);
        let promise : *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ = & mut ( * ((std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_const_std_basic_string_char__ref__promise_type ) ) . __base ;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_28: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_28 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { value_ : *const Vec<libc::c_char> , root_ : *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , top_ : std_coroutine_handle_void_ , parent_ : std_coroutine_handle_void_ , exception_ : ExceptionPtr , }
impl std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub unsafe fn initial_suspend ( this: LvalueRef<Const<Self>> , ) -> std_suspend_always { let this = (this.as_ptr() as *const std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return <std_suspend_always >::default() ;
} pub unsafe fn final_suspend ( this: LvalueRef<Const<Self>> , ) -> std___generator_promise_const_std_basic_string_char__ref__Final { let this = (this.as_ptr() as *const std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return <std___generator_promise_const_std_basic_string_char__ref__Final >::default() ;
} pub unsafe fn return_void ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); } pub unsafe fn unhandled_exception ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); if ! ( std_coroutine_handle_void_::to_bool ( LvalueRef::bind(&raw const ( * this ) . parent_ ) , ) ) { ::libcc2rs::rethrow() ;
} ( * this ) . exception_ = libcc2rs::current_exception() ;
} pub unsafe fn start ( this: LvalueRef<Self> , mut handle : std_coroutine_handle_void_ , ) { let this = (this.as_ptr() as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); ( * this ) . top_ = handle ;
} pub unsafe fn resume ( this: LvalueRef<Const<Self>> , ) { let this = (this.as_ptr() as *const std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); std_coroutine_handle_void_::resume ( LvalueRef::bind(&raw const ( * this ) . top_ ) , ) ;
} pub unsafe fn value ( this: LvalueRef<Const<Self>> , ) -> *const Vec<libc::c_char> { let this = (this.as_ptr() as *const std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return ( * this ) . value_ ;
} pub unsafe fn root ( this: LvalueRef<Self> , ) -> *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let this = (this.as_ptr() as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return if ! ( ( * this ) . root_ ).is_null() { ( * this ) . root_ } else { this } ;
} pub unsafe fn set_value ( this: LvalueRef<Self> , mut value : *const Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); ( * std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::root ( LvalueRef::bind(this ) , ) ) . value_ = value ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); (&raw mut (*this).value_).write(( * _a0 ) . value_ ); (&raw mut (*this).root_).write(( * _a0 ) . root_ ); (&raw mut (*this).top_).write(( * _a0 ) . top_ ); (&raw mut (*this).parent_).write(( * _a0 ) . parent_ ); (&raw mut (*this).exception_).write(::std::mem::take((&mut ( * _a0 ) . exception_ )) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).value_).write(std::ptr::null() ); (&raw mut (*this).root_).write(std::ptr::null_mut() ); (&raw mut (*this).top_).write(<std_coroutine_handle_void_ >::default() ); (&raw mut (*this).parent_).write(<std_coroutine_handle_void_ >::default() ); (&raw mut (*this).exception_).write(ExceptionPtr::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___generator_promise_int_ref__Final {
    __empty: u8,
}
impl std___generator_promise_int_ref__Final {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref__Final);
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref__Final);
    }
    pub unsafe fn await_suspend_2_struct_std_generator_int_ref__promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std___generator_promise_int_ref__Final);
        let promise : *mut std___generator_promise_int_ref_ = & mut ( * ((std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_int_ref__promise_type ) ) . __base ;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_29: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_29 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___generator_promise_int_ref_ {
    value_: *mut i32,
    root_: *mut std___generator_promise_int_ref_,
    top_: std_coroutine_handle_void_,
    parent_: std_coroutine_handle_void_,
    exception_: ExceptionPtr,
}
impl std___generator_promise_int_ref_ {
    pub unsafe fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref_);
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(
        this: LvalueRef<Const<Self>>,
    ) -> std___generator_promise_int_ref__Final {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref_);
        return <std___generator_promise_int_ref__Final>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref_);
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_ref_);
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*this).parent_))) {
            ::libcc2rs::rethrow();
        }
        (*this).exception_ = libcc2rs::current_exception();
    }
    pub unsafe fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_ref_);
        (*this).top_ = handle;
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref_);
        std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const (*this).top_));
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std___generator_promise_int_ref_);
        return (*this).value_;
    }
    pub unsafe fn root(this: LvalueRef<Self>) -> *mut std___generator_promise_int_ref_ {
        let this = (this.as_ptr() as *mut std___generator_promise_int_ref_);
        return if !((*this).root_).is_null() {
            (*this).root_
        } else {
            this
        };
    }
    pub unsafe fn set_value(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std___generator_promise_int_ref_);
        (*std___generator_promise_int_ref_::root(LvalueRef::bind(this))).value_ = value;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___generator_promise_int_ref_>) {
        let _a0 = (_a0.as_ptr() as *mut std___generator_promise_int_ref_);
        (&raw mut (*this).value_).write((*_a0).value_);
        (&raw mut (*this).root_).write((*_a0).root_);
        (&raw mut (*this).top_).write((*_a0).top_);
        (&raw mut (*this).parent_).write((*_a0).parent_);
        (&raw mut (*this).exception_).write(::std::mem::take((&mut (*_a0).exception_)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value_).write(std::ptr::null_mut());
        (&raw mut (*this).root_).write(std::ptr::null_mut());
        (&raw mut (*this).top_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).parent_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___generator_promise_const_int_ref__Final {
    __empty: u8,
}
impl std___generator_promise_const_int_ref__Final {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref__Final);
        return false;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref__Final);
    }
    pub unsafe fn await_suspend_2_struct_std_generator_const_int_ref__promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref__Final);
        let promise : *mut std___generator_promise_const_int_ref_ = & mut ( * ((std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_const_int_ref__promise_type ) ) . __base ;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_30: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_30 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
    pub unsafe fn await_suspend_2_struct_std_generator_const_int_ref__int__promise_type(
        this: LvalueRef<Const<Self>>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref__Final);
        let promise : *mut std___generator_promise_const_int_ref_ = & mut ( * ((std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise ( LvalueRef::bind(&raw const handle ) , ) ).as_ptr() as *mut std_generator_const_int_ref__int__promise_type ) ) . __base ;
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*promise).parent_))) {
            return {
                temporary!(__tmp_31: std_coroutine_handle_std_noop_coroutine_promise_ = ZeroInitialization::zero_init());
                std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(&(*(temporary!(__tmp_31 = noop_coroutine_20())))),
                )
            };
        }
        (*(*promise).root_).top_ = (*promise).parent_;
        return (*promise).parent_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___generator_promise_const_int_ref_ {
    value_: *const i32,
    root_: *mut std___generator_promise_const_int_ref_,
    top_: std_coroutine_handle_void_,
    parent_: std_coroutine_handle_void_,
    exception_: ExceptionPtr,
}
impl std___generator_promise_const_int_ref_ {
    pub unsafe fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
        return <std_suspend_always>::default();
    }
    pub unsafe fn final_suspend(
        this: LvalueRef<Const<Self>>,
    ) -> std___generator_promise_const_int_ref__Final {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
        return <std___generator_promise_const_int_ref__Final>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___generator_promise_const_int_ref_);
        if !(std_coroutine_handle_void_::to_bool(LvalueRef::bind(&raw const (*this).parent_))) {
            ::libcc2rs::rethrow();
        }
        (*this).exception_ = libcc2rs::current_exception();
    }
    pub unsafe fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = (this.as_ptr() as *mut std___generator_promise_const_int_ref_);
        (*this).top_ = handle;
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
        std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const (*this).top_));
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
        return (*this).value_;
    }
    pub unsafe fn nest(
        this: LvalueRef<Self>,
        mut parent: std_coroutine_handle_void_,
        mut handle: std_coroutine_handle_void_,
        mut root: *mut std___generator_promise_const_int_ref_,
    ) {
        let this = (this.as_ptr() as *mut std___generator_promise_const_int_ref_);
        (*this).parent_ = parent;
        (*this).root_ = root;
        (*root).top_ = handle;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const std___generator_promise_const_int_ref_);
        if !((*this).exception_).is_null() {
            libcc2rs::rethrow_exception(((*this).exception_.clone()));
        }
    }
    pub unsafe fn root(this: LvalueRef<Self>) -> *mut std___generator_promise_const_int_ref_ {
        let this = (this.as_ptr() as *mut std___generator_promise_const_int_ref_);
        return if !((*this).root_).is_null() {
            (*this).root_
        } else {
            this
        };
    }
    pub unsafe fn set_value(this: LvalueRef<Self>, mut value: *const i32) {
        let this = (this.as_ptr() as *mut std___generator_promise_const_int_ref_);
        (*std___generator_promise_const_int_ref_::root(LvalueRef::bind(this))).value_ = value;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std___generator_promise_const_int_ref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___generator_promise_const_int_ref_);
        (&raw mut (*this).value_).write((*_a0).value_);
        (&raw mut (*this).root_).write((*_a0).root_);
        (&raw mut (*this).top_).write((*_a0).top_);
        (&raw mut (*this).parent_).write((*_a0).parent_);
        (&raw mut (*this).exception_).write(::std::mem::take((&mut (*_a0).exception_)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value_).write(std::ptr::null());
        (&raw mut (*this).root_).write(std::ptr::null_mut());
        (&raw mut (*this).top_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).parent_).write(<std_coroutine_handle_void_>::default());
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
            }
        });
    }
}
pub unsafe fn iota_51(__return: *mut std_generator_int__void__void_, mut n: i32) {
    let __promise = {
        let __p: *mut std_generator_int__promise_type =
            Box::leak(Box::new(<std_generator_int__promise_type>::zero_init()));
        std_generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int__promise_type::get_return_object(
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
                    temporary!(__tmp_32: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_3: *mut std_suspend_always = temporary!(
                            __tmp_32 = std___generator_promise_int_refref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_3),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_33: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_3 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_33 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_3)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { let mut i : i32 = 0 ;
;
;
'loop_: while ( ( i ) < ( n ) ) { 'for_body: { { temporary!(__tmp_34: std_generator_int__promise_type_Copy = ZeroInitialization::zero_init());{ let __awaiter_4: *mut std_generator_int__promise_type_Copy  = temporary!(__tmp_34 = std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & i ) , ) ) ;if !(std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) ){ let __await_suspend = {  move || unsafe { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_4 ) ) , ) } } ;
} i .prefix_inc() ;
} } } std___generator_promise_int_refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_refref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_35: std___generator_promise_int_refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_5: *mut std___generator_promise_int_refref__Final = temporary!(
                            __tmp_35 = std___generator_promise_int_refref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_refref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_5)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_36: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_36 = std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_5 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_refref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_5),
                        ))
                    }
                };
            }
        }
    });
}
pub unsafe fn strs_52(
    __return: *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_,
) {
    let __promise = {
        let __p: *mut std_generator_std_basic_string_char___promise_type = Box::leak(Box::new(
            <std_generator_std_basic_string_char___promise_type>::zero_init(),
        ));
        std_generator_std_basic_string_char___promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_std_basic_string_char___promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_37: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_6: *mut std_suspend_always  = temporary!(__tmp_37 = std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::initial_suspend ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ) ;
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_6),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_38: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_6 ) ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_38 = std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(&raw const (*__awaiter_6)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut s : Vec<libc::c_char> = std::slice::from_raw_parts((c"l" .as_ptr() ), (0..).take_while(|&i| *(c"l" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ;
;
let _dtor_s = DestroyGuard::new(&raw mut s) ;
;
{ temporary!(__tmp_39: std_generator_std_basic_string_char___promise_type_Copy = ZeroInitialization::zero_init());{ let __awaiter_7: *mut std_generator_std_basic_string_char___promise_type_Copy  = temporary!(__tmp_39, std_generator_std_basic_string_char___promise_type::yield_value_3 ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_39 , LvalueRef ::bind ( & s ) , ) ) ;if !(std_generator_std_basic_string_char___promise_type_Copy::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , ) ){ let __await_suspend = {  move || unsafe { std_generator_std_basic_string_char___promise_type_Copy::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame , ) , ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_std_basic_string_char___promise_type_Copy::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_7 ) ) , ) } } ;
{ temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_40: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_8: *mut std_suspend_always  = temporary!(__tmp_40 = ( { temporary!(__tmp_41 = {let mut __tmp2 = ((s ).clone()); __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts( (c"r" .as_ptr() ), (0..).position(|i| *(c"r" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} ); std_generator_std_basic_string_char___promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut __tmp_41 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_42: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_42 = std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_8 ) ) , ) } } ;
{ temporary!(__tmp_44: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_43: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_9: *mut std_suspend_always  = temporary!(__tmp_43 = ( { temporary!(__tmp_44 = std::slice::from_raw_parts((c"lit" .as_ptr() ), (0..).take_while(|&i| *(c"lit" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_generator_std_basic_string_char___promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut __tmp_44 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_45: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_45 = std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_9 ) ) , ) } } ;
libc::puts(((s ).as_ptr() )) ;
} std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe { std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::unhandled_exception ( LvalueRef::bind(&raw mut ( * __promise ) . __base ) , ) ;
; }).await;
                }
                {
                    temporary!(__tmp_46: std___generator_promise_std_basic_string_char__refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_10: *mut std___generator_promise_std_basic_string_char__refref__Final  = temporary!(__tmp_46 = std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::final_suspend ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ) ;
                        if !(std___generator_promise_std_basic_string_char__refref__Final::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_47: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_47 = std___generator_promise_std_basic_string_char__refref__Final::await_suspend_2_struct_std_generator_class_std_basic_string_char____promise_type ( LvalueRef::bind(&raw const ( * __awaiter_10 ) ) , std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; }
                        std___generator_promise_std_basic_string_char__refref__Final::await_resume(
                            LvalueRef::bind(&raw const (*__awaiter_10)),
                        )
                    }
                };
            }
        }
    });
}
pub unsafe fn refs_53(
    __return: *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_,
    v: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) {
    let v = (v.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let __promise = {
        let __p: *mut std_generator_const_std_basic_string_char__ref__promise_type = Box::leak(
            Box::new(<std_generator_const_std_basic_string_char__ref__promise_type>::zero_init()),
        );
        std_generator_const_std_basic_string_char__ref__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_const_std_basic_string_char__ref__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &v;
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
                    temporary!(__tmp_48: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_11: *mut std_suspend_always  = temporary!(__tmp_48 = std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::initial_suspend ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ) ;
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_11),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_49: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_11 ) ) , std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_49 = std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_11),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { ;
let mut __begin1 : RandomAccessIterator<Vec<libc::c_char>> = (( * v ) ).begin() ;
;
;
let mut __end1 : RandomAccessIterator<Vec<libc::c_char>> = (( * v ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let s : *const Vec<libc::c_char> = & ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *const Vec<libc::c_char> ) ) ;
;
;
{ temporary!(__tmp_50: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_12: *mut std_suspend_always  = temporary!(__tmp_50 = std_generator_const_std_basic_string_char__ref__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( s ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_51: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_51 = std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_12 ) ) , ) } } ;
} } } std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe { std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::unhandled_exception ( LvalueRef::bind(&raw mut ( * __promise ) . __base ) , ) ;
; }).await;
                }
                {
                    temporary!(__tmp_52: std___generator_promise_const_std_basic_string_char__ref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_13: *mut std___generator_promise_const_std_basic_string_char__ref__Final  = temporary!(__tmp_52 = std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::final_suspend ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ) ;
                        if !(std___generator_promise_const_std_basic_string_char__ref__Final::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_13 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_53: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_53 = std___generator_promise_const_std_basic_string_char__ref__Final::await_suspend_2_struct_std_generator_const_class_std_basic_string_char__ref__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_13 ) ) , std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; }
                        std___generator_promise_const_std_basic_string_char__ref__Final::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_13 ) ) , )
                    }
                };
            }
        }
    });
}
pub unsafe fn muts_54(
    __return: *mut std_generator_int_ref__void__void_,
    v: LvalueRef<CxxVector<i32>>,
) {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    let __promise = {
        let __p: *mut std_generator_int_ref__promise_type =
            Box::leak(Box::new(<std_generator_int_ref__promise_type>::zero_init()));
        std_generator_int_ref__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int_ref__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &v;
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
                    temporary!(__tmp_54: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_14: *mut std_suspend_always = temporary!(
                            __tmp_54 = std___generator_promise_int_ref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_14),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_55: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_14 ) ) , std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_55 = std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_14),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { ;
let mut __begin1 : RandomAccessIterator<i32> = (( * v ) ).begin() ;
;
;
let mut __end1 : RandomAccessIterator<i32> = (( * v ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let i : *mut i32 = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ;
;
;
{ temporary!(__tmp_56: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_15: *mut std_suspend_always  = temporary!(__tmp_56 = std_generator_int_ref__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( i ) , ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_57: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_15 ) ) , ) } } ;
} } } std___generator_promise_int_ref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_ref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_58: std___generator_promise_int_ref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_16: *mut std___generator_promise_int_ref__Final = temporary!(
                            __tmp_58 = std___generator_promise_int_ref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_ref__Final::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_16),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_59: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std___generator_promise_int_ref__Final::await_suspend_2_struct_std_generator_int_ref__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_16 ) ) , std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_ref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_16),
                        ))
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
pub struct Tree_ {
    pub v: i32,
    pub l: *mut Tree_,
    pub r: *mut Tree_,
}
pub unsafe fn walk_55(__return: *mut std_generator_int__void__void_, mut t: *mut Tree_) {
    let __promise = {
        let __p: *mut std_generator_int__promise_type =
            Box::leak(Box::new(<std_generator_int__promise_type>::zero_init()));
        std_generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _ = &t;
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
                    temporary!(__tmp_60: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_17: *mut std_suspend_always = temporary!(
                            __tmp_60 = std___generator_promise_int_refref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_17),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_61: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_17 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_61 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_17),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { if ! ( t ).is_null() { { temporary!(__tmp_64: std_generator_int__void__void_ = ZeroInitialization::zero_init());temporary!(__tmp_63: std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ = ZeroInitialization::zero_init());temporary!(__tmp_62: std_generator_int__promise_type_Nested_std_generator_int__void__void__ = ZeroInitialization::zero_init());{ let __awaiter_18: *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__  = temporary!(__tmp_62, ( { temporary!(__tmp_63 = std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_64, walk_55 ( &raw mut __tmp_64 , ( * t ) . l , ) ) , allocator : CxxAllocator::zero_init() , } ); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_62 , ParameterObject::bind(& mut __tmp_63) , ) } ) ) ;if !(std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_18 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_65: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_65 = std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , ) } } ;
{ temporary!(__tmp_66: std_generator_int__promise_type_Copy = ZeroInitialization::zero_init());{ let __awaiter_19: *mut std_generator_int__promise_type_Copy  = temporary!(__tmp_66 = std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & ( * t ) . v ) , ) ) ;if !(std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_19 ) ) , ) ){ let __await_suspend = {  move || unsafe { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_19 ) ) , ) } } ;
{ temporary!(__tmp_69: std_generator_int__void__void_ = ZeroInitialization::zero_init());temporary!(__tmp_68: std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ = ZeroInitialization::zero_init());temporary!(__tmp_67: std_generator_int__promise_type_Nested_std_generator_int__void__void__ = ZeroInitialization::zero_init());{ let __awaiter_20: *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__  = temporary!(__tmp_67, ( { temporary!(__tmp_68 = std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_69, walk_55 ( &raw mut __tmp_69 , ( * t ) . r , ) ) , allocator : CxxAllocator::zero_init() , } ); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_67 , ParameterObject::bind(& mut __tmp_68) , ) } ) ) ;if !(std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_20 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_70: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_70 = std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) } } ;
} } std___generator_promise_int_refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_refref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_71: std___generator_promise_int_refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_21: *mut std___generator_promise_int_refref__Final = temporary!(
                            __tmp_71 = std___generator_promise_int_refref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_refref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_21)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_72: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_72 = std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_21 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_refref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_21),
                        ))
                    }
                };
            }
        }
    });
}
pub unsafe fn crefs_56(__return: *mut std_generator_const_int_ref__void__void_) {
    let __promise = {
        let __p: *mut std_generator_const_int_ref__promise_type = Box::leak(Box::new(
            <std_generator_const_int_ref__promise_type>::zero_init(),
        ));
        std_generator_const_int_ref__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_const_int_ref__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_73: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_22: *mut std_suspend_always = temporary!(
                            __tmp_73 = std___generator_promise_const_int_ref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_22),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_74: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_22 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_74 = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_22),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_76: i32 = ZeroInitialization::zero_init());temporary!(__tmp_75: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_23: *mut std_suspend_always  = temporary!(__tmp_75 = ( { temporary!(__tmp_76 = 5 ); std_generator_const_int_ref__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & mut __tmp_76 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_77: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_77 = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_23 ) ) , ) } } ;
} std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_const_int_ref_::unhandled_exception(
                            LvalueRef::bind(&raw mut (*__promise).__base),
                        );
                    })
                    .await;
                }
                {
                    temporary!(__tmp_78: std___generator_promise_const_int_ref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_24: *mut std___generator_promise_const_int_ref__Final = temporary!(
                            __tmp_78 = std___generator_promise_const_int_ref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_const_int_ref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_24)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_79: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_79 = std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_24 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_const_int_ref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_24),
                        ))
                    }
                };
            }
        }
    });
}
pub unsafe fn mixed_57(__return: *mut std_generator_const_int_ref__void__void_) {
    let __promise = {
        let __p: *mut std_generator_const_int_ref__promise_type = Box::leak(Box::new(
            <std_generator_const_int_ref__promise_type>::zero_init(),
        ));
        std_generator_const_int_ref__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_const_int_ref__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_80: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_25: *mut std_suspend_always = temporary!(
                            __tmp_80 = std___generator_promise_const_int_ref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_25),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_81: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_25 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_81 = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_25),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(v, (CxxVector<i32> ), |v| Constructor::construct((v), ((& mut (CxxInitializerList::new(((& mut ([ 7 , 8 , ] )  as *const i32 )), 2) )).bind_parameter_object(),)) ); ;
;
{ temporary!(__tmp_83: std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ = ZeroInitialization::zero_init());temporary!(__tmp_82: std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ = ZeroInitialization::zero_init());{ let __awaiter_26: *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__  = temporary!(__tmp_82, ( { temporary!(__tmp_83 = std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ { range : & mut v , allocator : CxxAllocator::zero_init() , } ); std_generator_const_int_ref__promise_type::yield_value_6_class_std_vector_int__ref_class_std_allocator_enum_std_byte_ ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_82 , ParameterObject::bind(& mut __tmp_83) , ) } ) ) ;if !(std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_26 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_84: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_84 = std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_26 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_26 ) ) , ) } } ;
{ temporary!(__tmp_87: std_generator_const_int_ref__void__void_ = ZeroInitialization::zero_init());temporary!(__tmp_86: std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ = ZeroInitialization::zero_init());temporary!(__tmp_85: std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ = ZeroInitialization::zero_init());{ let __awaiter_27: *mut std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__  = temporary!(__tmp_85, ( { temporary!(__tmp_86 = std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_87, crefs_56 ( &raw mut __tmp_87 , ) ) , allocator : CxxAllocator::zero_init() , } ); std_generator_const_int_ref__promise_type::yield_value_4_const_int_ref_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_85 , ParameterObject::bind(& mut __tmp_86) , ) } ) ) ;if !(std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_27 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_88: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_88 = std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_27 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_27 ) ) , ) } } ;
{ temporary!(__tmp_90: i32 = ZeroInitialization::zero_init());temporary!(__tmp_89: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_28: *mut std_suspend_always  = temporary!(__tmp_89 = ( { temporary!(__tmp_90 = 99 ); std_generator_const_int_ref__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & mut __tmp_90 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_28 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_91: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_28 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_91 = std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_28 ) ) , ) } } ;
} std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_const_int_ref_::unhandled_exception(
                            LvalueRef::bind(&raw mut (*__promise).__base),
                        );
                    })
                    .await;
                }
                {
                    temporary!(__tmp_92: std___generator_promise_const_int_ref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_29: *mut std___generator_promise_const_int_ref__Final = temporary!(
                            __tmp_92 = std___generator_promise_const_int_ref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_const_int_ref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_29)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_93: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_93 = std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_29 ) ) , std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_const_int_ref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_29),
                        ))
                    }
                };
            }
        }
    });
}
pub unsafe fn thrower_58(__return: *mut std_generator_int__void__void_) {
    let __promise = {
        let __p: *mut std_generator_int__promise_type =
            Box::leak(Box::new(<std_generator_int__promise_type>::zero_init()));
        std_generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_94: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_30: *mut std_suspend_always = temporary!(
                            __tmp_94 = std___generator_promise_int_refref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_30),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_95: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_30 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_95 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_30),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { { temporary!(__tmp_97: i32 = ZeroInitialization::zero_init());temporary!(__tmp_96: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_31: *mut std_suspend_always  = temporary!(__tmp_96 = ( { temporary!(__tmp_97 = 1 ); std_generator_int__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut __tmp_97 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_31 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_98: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_31 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_98 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_31 ) ) , ) } } ;
::libcc2rs::throw_unsafe({ let __p: *mut std_runtime_error  = Box::leak(Box::new(<std_runtime_error >::zero_init())); std_runtime_error::constructor_2(__p, c"inner" .as_ptr() ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((base_ptr!(__p, __base) as *mut std_exception ))), ]) ;
} std___generator_promise_int_refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_refref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_99: std___generator_promise_int_refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_32: *mut std___generator_promise_int_refref__Final = temporary!(
                            __tmp_99 = std___generator_promise_int_refref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_refref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_32)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_100: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_100 = std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_32 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_refref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_32),
                        ))
                    }
                };
            }
        }
    });
}
pub unsafe fn outer_59(__return: *mut std_generator_int__void__void_) {
    let __promise = {
        let __p: *mut std_generator_int__promise_type =
            Box::leak(Box::new(<std_generator_int__promise_type>::zero_init()));
        std_generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_101: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_33: *mut std_suspend_always = temporary!(
                            __tmp_101 = std___generator_promise_int_refref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_33),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_102: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_33 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_102 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_33),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { match ::libcc2rs::coroutine::catch::<()>(&["St9exception", ], async { unsafe { { temporary!(__tmp_105: std_generator_int__void__void_ = ZeroInitialization::zero_init());temporary!(__tmp_104: std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ = ZeroInitialization::zero_init());temporary!(__tmp_103: std_generator_int__promise_type_Nested_std_generator_int__void__void__ = ZeroInitialization::zero_init());{ let __awaiter_34: *mut std_generator_int__promise_type_Nested_std_generator_int__void__void__  = temporary!(__tmp_103, ( { temporary!(__tmp_104 = std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_105, thrower_58 ( &raw mut __tmp_105 , ) ) , allocator : CxxAllocator::zero_init() , } ); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind(&raw mut ( * __promise ) ) , &raw mut __tmp_103 , ParameterObject::bind(& mut __tmp_104) , ) } ) ) ;if !(std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_34 ) ) , ) ){ let __await_suspend = {  move || unsafe { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_106: std_coroutine_handle_void_ = ZeroInitialization::zero_init());std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_106 = std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_34 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_34 ) ) , ) } } ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<*mut std_exception >("St9exception") { let e : *mut std_exception = __thrown ;
libc:: printf ( c"[%s] " .as_ptr() as *const libc::c_char , ( std_exception::what_virtual ( LvalueRef::bind(&raw const ( * e ) ) , ) ) , ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
{ temporary!(__tmp_108: i32 = ZeroInitialization::zero_init());temporary!(__tmp_107: std_suspend_always = ZeroInitialization::zero_init());{ let __awaiter_35: *mut std_suspend_always  = temporary!(__tmp_107 = ( { temporary!(__tmp_108 = 2 ); std_generator_int__promise_type::yield_value_2 ( LvalueRef::bind(&raw mut ( * __promise ) ) , RvalueRef ::bind ( & mut __tmp_108 ) , ) } ) ) ;if !(std_suspend_always::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_35 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_109: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_35 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_109 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_suspend_always::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_35 ) ) , ) } } ;
::libcc2rs::throw_unsafe({ let __p: *mut std_runtime_error  = Box::leak(Box::new(<std_runtime_error >::zero_init())); std_runtime_error::constructor_2(__p, c"outer" .as_ptr() ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((base_ptr!(__p, __base) as *mut std_exception ))), ]) ;
} std___generator_promise_int_refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_refref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_110: std___generator_promise_int_refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_36: *mut std___generator_promise_int_refref__Final = temporary!(
                            __tmp_110 = std___generator_promise_int_refref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_refref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_36)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_111: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_111 = std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_36 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_refref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_36),
                        ))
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
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Guard {
    __empty: u8,
}
impl Destructible for Guard {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut Guard);
        libc::puts((c"guard".as_ptr()));
    }
}
pub unsafe fn forever_60(__return: *mut std_generator_int__void__void_) {
    let __promise = {
        let __p: *mut std_generator_int__promise_type =
            Box::leak(Box::new(<std_generator_int__promise_type>::zero_init()));
        std_generator_int__promise_type::constructor_1(__p);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create(((__promise) as *mut ::libc::c_void));
    std_generator_int__promise_type::get_return_object(
        LvalueRef::bind(&raw mut (*__promise)),
        __return,
    );
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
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
                    temporary!(__tmp_112: std_suspend_always = ZeroInitialization::zero_init());
                    {
                        let __awaiter_37: *mut std_suspend_always = temporary!(
                            __tmp_112 = std___generator_promise_int_refref_::initial_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std_suspend_always::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_37),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_113: std_coroutine_handle_std_generator_int__void__void__promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_always::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_37 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_113 = std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_always::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_37),
                        ))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut g : Guard = <Guard >::default() ;
;
let _dtor_g = DestroyGuard::new(&raw mut g) ;
;
{ let mut i : i32 = 0 ;
;
;
'loop_: while true { 'for_body: { { temporary!(__tmp_114: std_generator_int__promise_type_Copy = ZeroInitialization::zero_init());{ let __awaiter_38: *mut std_generator_int__promise_type_Copy  = temporary!(__tmp_114 = std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind(&raw mut ( * __promise ) ) , LvalueRef ::bind ( & i ) , ) ) ;if !(std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind(&raw const ( * __awaiter_38 ) ) , ) ){ let __await_suspend = {  move || unsafe { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_38 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind(&raw const ( * __awaiter_38 ) ) , ) } } ;
} i .prefix_inc() ;
} } } std___generator_promise_int_refref_::return_void ( LvalueRef::bind(&raw const ( * __promise ) . __base ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        std___generator_promise_int_refref_::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise).__base,
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_115: std___generator_promise_int_refref__Final = ZeroInitialization::zero_init());
                    {
                        let __awaiter_39: *mut std___generator_promise_int_refref__Final = temporary!(
                            __tmp_115 = std___generator_promise_int_refref_::final_suspend(
                                LvalueRef::bind(&raw const (*__promise).__base),
                            )
                        );
                        if !(std___generator_promise_int_refref__Final::await_ready(
                            LvalueRef::bind(&raw const (*__awaiter_39)),
                        )) {
                            let __await_suspend = {
                                move || unsafe {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_116: std_coroutine_handle_void_ = ZeroInitialization::zero_init());
                                        std_coroutine_handle_void_::address ( LvalueRef::bind(& ( * (temporary!(__tmp_116 = std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind(&raw const ( * __awaiter_39 ) ) , std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame , ) , ) ) ) ) ) , )
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std___generator_promise_int_refref__Final::await_resume(LvalueRef::bind(
                            &raw const (*__awaiter_39),
                        ))
                    }
                };
            }
        }
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_117: std_generator_int__void__void_ = ZeroInitialization::zero_init());
        let __range1: *mut std_generator_int__void__void_ =
            temporary!(__tmp_117, iota_51(&raw mut __tmp_117, 4,));
        object!(__begin1, (std_generator_int__Iterator), |__begin1| {
            std_generator_int__void__void_::begin(LvalueRef::bind(&raw mut (*__range1)), __begin1)
        });
        let mut __end1: std_default_sentinel_t =
            std_generator_int__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _i: *const std_generator_int__Iterator = &__begin1;
            operator_eq_17(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let mut i: i32 = (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *mut i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (i));
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut __begin1));
        }
    }
    libc::puts((c"".as_ptr()));
    {
        temporary!(__tmp_118: std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ = ZeroInitialization::zero_init());
        let __range1 : *mut std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ = temporary!(__tmp_118, strs_52 ( &raw mut __tmp_118 , ) ) ;
        object!(
            __begin1,
            (std_generator_std_basic_string_char___Iterator),
            |__begin1| {
                std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , __begin1 , )
            }
        );
        let mut __end1 : std_default_sentinel_t = std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::end ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _i: *const std_generator_std_basic_string_char___Iterator = &__begin1;
            operator_eq_45(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let s: *mut Vec<libc::c_char> =
                    &mut (*((std_generator_std_basic_string_char___Iterator::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *mut Vec<libc::c_char>));
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*s).as_ptr()));
            }
            std_generator_std_basic_string_char___Iterator::operator_inc_5(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
        temporary!(__tmp_119: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_119 = [
                        std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"bb".as_ptr()),
                            (0..).take_while(|&i| *(c"bb".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_120: std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ = ZeroInitialization::zero_init());
        let __range1 : *mut std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ = temporary!(__tmp_120, refs_53 ( &raw mut __tmp_120 , LvalueRef ::bind ( & v ) , ) ) ;
        object!(
            __begin1,
            (std_generator_const_std_basic_string_char__ref__Iterator),
            |__begin1| {
                std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , __begin1 , )
            }
        );
        let mut __end1 : std_default_sentinel_t = std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::end ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _i: *const std_generator_const_std_basic_string_char__ref__Iterator = &__begin1;
            operator_eq_46(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let s: *const Vec<libc::c_char> =
                    &(*((std_generator_const_std_basic_string_char__ref__Iterator::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *const Vec<libc::c_char>));
                libc::printf(
                    c"%s %d ".as_ptr() as *const libc::c_char,
                    ((*s).as_ptr()),
                    (((s)
                        == ((&mut (*(v).element((0_usize))) as *mut Vec<libc::c_char>)
                            .cast_const())) as i32),
                );
            }
            std_generator_const_std_basic_string_char__ref__Iterator::operator_inc_5(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    libc::puts((c"".as_ptr()));
    object!(m, (CxxVector<i32>), |m| Constructor::construct(
        (m),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_121: std_generator_int_ref__void__void_ = ZeroInitialization::zero_init());
        let __range1: *mut std_generator_int_ref__void__void_ = temporary!(
            __tmp_121,
            muts_54(&raw mut __tmp_121, LvalueRef::bind(&mut m),)
        );
        object!(__begin1, (std_generator_int_ref__Iterator), |__begin1| {
            std_generator_int_ref__void__void_::begin(
                LvalueRef::bind(&raw mut (*__range1)),
                __begin1,
            )
        });
        let mut __end1: std_default_sentinel_t =
            std_generator_int_ref__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _i: *const std_generator_int_ref__Iterator = &__begin1;
            operator_eq_47(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let i: *mut i32 = &mut (*((std_generator_int_ref__Iterator::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *mut i32));
                (*i) *= 10;
            }
            std_generator_int_ref__Iterator::operator_inc_5(LvalueRef::bind(&raw mut __begin1));
        }
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(m).element((0_usize))),
        (*(m).element((2_usize))),
    );
    let mut a: Tree_ = Tree_ {
        v: 1,
        l: std::ptr::null_mut(),
        r: std::ptr::null_mut(),
    };
    let mut c: Tree_ = Tree_ {
        v: 3,
        l: std::ptr::null_mut(),
        r: std::ptr::null_mut(),
    };
    let mut d: Tree_ = Tree_ {
        v: 5,
        l: std::ptr::null_mut(),
        r: std::ptr::null_mut(),
    };
    let mut b: Tree_ = Tree_ {
        v: 2,
        l: (&mut a as *mut Tree_),
        r: (&mut c as *mut Tree_),
    };
    let mut e: Tree_ = Tree_ {
        v: 4,
        l: (&mut b as *mut Tree_),
        r: (&mut d as *mut Tree_),
    };
    {
        temporary!(__tmp_122: std_generator_int__void__void_ = ZeroInitialization::zero_init());
        let __range1: *mut std_generator_int__void__void_ = temporary!(
            __tmp_122,
            walk_55(&raw mut __tmp_122, (&mut e as *mut Tree_),)
        );
        object!(__begin1, (std_generator_int__Iterator), |__begin1| {
            std_generator_int__void__void_::begin(LvalueRef::bind(&raw mut (*__range1)), __begin1)
        });
        let mut __end1: std_default_sentinel_t =
            std_generator_int__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _i: *const std_generator_int__Iterator = &__begin1;
            operator_eq_17(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let mut i: i32 = (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *mut i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (i));
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut __begin1));
        }
    }
    libc::puts((c"".as_ptr()));
    {
        temporary!(__tmp_123: std_generator_const_int_ref__void__void_ = ZeroInitialization::zero_init());
        let __range1: *mut std_generator_const_int_ref__void__void_ =
            temporary!(__tmp_123, mixed_57(&raw mut __tmp_123,));
        object!(
            __begin1,
            (std_generator_const_int_ref__Iterator),
            |__begin1| std_generator_const_int_ref__void__void_::begin(
                LvalueRef::bind(&raw mut (*__range1)),
                __begin1,
            )
        );
        let mut __end1: std_default_sentinel_t =
            std_generator_const_int_ref__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _i: *const std_generator_const_int_ref__Iterator = &__begin1;
            operator_eq_48(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let mut i: i32 = (*((std_generator_const_int_ref__Iterator::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (i));
            }
            std_generator_const_int_ref__Iterator::operator_inc_5(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc::puts((c"".as_ptr()));
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        {
            temporary!(__tmp_124: std_generator_int__void__void_ = ZeroInitialization::zero_init());
            let __range1: *mut std_generator_int__void__void_ =
                temporary!(__tmp_124, outer_59(&raw mut __tmp_124,));
            object!(__begin1, (std_generator_int__Iterator), |__begin1| {
                std_generator_int__void__void_::begin(
                    LvalueRef::bind(&raw mut (*__range1)),
                    __begin1,
                )
            });
            let mut __end1: std_default_sentinel_t =
                std_generator_int__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
            'loop_: while !({
                let _i: *const std_generator_int__Iterator = &__begin1;
                operator_eq_17(LvalueRef::bind(_i), __end1)
            }) {
                'for_body: {
                    let mut i: i32 = (*((std_generator_int__Iterator::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *mut i32));
                    libc::printf(c"%d ".as_ptr() as *const libc::c_char, (i));
                }
                std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut __begin1));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::puts((std_exception::what_virtual(LvalueRef::bind(&raw const (*e)))));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_125: std_generator_int__void__void_ = ZeroInitialization::zero_init());
        let __range1: *mut std_generator_int__void__void_ =
            temporary!(__tmp_125, forever_60(&raw mut __tmp_125,));
        object!(__begin1, (std_generator_int__Iterator), |__begin1| {
            std_generator_int__void__void_::begin(LvalueRef::bind(&raw mut (*__range1)), __begin1)
        });
        let mut __end1: std_default_sentinel_t =
            std_generator_int__void__void_::end(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _i: *const std_generator_int__Iterator = &__begin1;
            operator_eq_17(LvalueRef::bind(_i), __end1)
        }) {
            'for_body: {
                let mut i: i32 = (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                    &raw const __begin1,
                )))
                .as_ptr() as *mut i32));
                if ((i) == (3)) {
                    break 'loop_;
                }
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut __begin1));
        }
    }
    {
        temporary!(__tmp_128: std_generator_int__void__void_ = ZeroInitialization::zero_init());
        temporary!(__tmp_130: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_129: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ = ZeroInitialization::zero_init());
        temporary!(__tmp_127: std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ = ZeroInitialization::zero_init());
        temporary!(__tmp_132: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_131: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_126: std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ = temporary!(__tmp_126, ( { temporary!(__tmp_127, ( { temporary!(__tmp_128, forever_60 ( &raw mut __tmp_128 , ) ); temporary!(__tmp_129 = ( { temporary!(__tmp_130 = FnPtr::<fn(i32 ,) -> i32 >::new ( | mut x : i32 , | -> i32 { unsafe { return ( ( x ) % ( 2 ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_std_generator_cpp_100_47_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_31)) . __base ) , RvalueRef ::bind ( & mut __tmp_130 ) , ) } ) ); operator_bitor_25 ( &raw mut __tmp_127 , RvalueRef ::bind ( & mut __tmp_128 ) , RvalueRef ::bind ( & mut __tmp_129 ) , ) } ) ); temporary!(__tmp_131 = ( { temporary!(__tmp_132 = 3 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_39)) . __base ) , RvalueRef ::bind ( & mut __tmp_132 ) , ) } ) ); operator_bitor_26 ( &raw mut __tmp_126 , RvalueRef ::bind ( & mut __tmp_127 ) , RvalueRef ::bind ( & mut __tmp_131 ) , ) } ) ) ;
        object!(__begin1, (std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ), |__begin1| std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::begin_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , __begin1 , ) );
        let mut __end1 : std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ = std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::end_7 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _y_: *const std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_  = & __begin1 ;
            operator_eq_32(LvalueRef::bind(_y_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut i : i32 = ( * ((std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ :: operator_deref_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ).as_ptr() as *mut i32 ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (i));
            }
            std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ :: operator_inc_11 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(g, (std_generator_int__void__void_), |g| iota_51(g, 3,));
    object!(it, (std_generator_int__Iterator), |it| {
        std_generator_int__void__void_::begin(LvalueRef::bind(&raw mut g), it)
    });
    std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((std_generator_int__Iterator::operator_deref(LvalueRef::bind(&raw const it))).as_ptr()
            as *mut i32)),
    );
    std_generator_int__Iterator::operator_post_inc_6(LvalueRef::bind(&raw mut it), 0);
    std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (({
            let _i: *const std_generator_int__Iterator = &it;
            operator_eq_17(
                LvalueRef::bind(_i),
                std_generator_int__void__void_::end(LvalueRef::bind(&raw const g)),
            )
        }) as i32),
    );
    0
}
pub unsafe fn ref_28(object: LvalueRef<FnPtr<fn(i32) -> i32>>) -> *mut FnPtr<fn(i32) -> i32> {
    let object = (object.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_3(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> i32>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_4(LvalueRef::bind((*wrapper)), RvalueRef::bind(args));
}
pub unsafe fn exchange_44(
    object: LvalueRef<std_coroutine_handle_std_generator_int__void__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_int__void__void__promise_type_>,
) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    let object =
        (object.as_ptr() as *mut std_coroutine_handle_std_generator_int__void__void__promise_type_);
    let value =
        (value.as_ptr() as *mut std_coroutine_handle_std_generator_int__void__void__promise_type_);
    let mut old: std_coroutine_handle_std_generator_int__void__void__promise_type_ = (*object);
    (*object) = (*value);
    return old;
}
pub unsafe fn exchange_49(
    object: LvalueRef<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_>,
) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    let object = (object.as_ptr()
        as *mut std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
    let value = (value.as_ptr()
        as *mut std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_);
    let mut old: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ =
        (*object);
    (*object) = (*value);
    return old;
}
pub unsafe fn exchange_50(
    object: LvalueRef<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>,
) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    let object = (object.as_ptr()
        as *mut std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
    let value = (value.as_ptr()
        as *mut std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_);
    let mut old: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
        (*object);
    (*object) = (*value);
    return old;
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_int__void__void__promise_type_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Adjacent_2_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_empty_view_std_tuple___;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__AdjacentTransform_2_;
impl MoveAssignable for std_generator_const_int_ref__Iterator {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_const_int_ref__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_const_int_ref__int__Iterator {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_const_int_ref__int__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_const_std_basic_string_char__ref__Iterator {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_generator_const_std_basic_string_char__ref__Iterator::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_generator_int_ref__Iterator {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_int_ref__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_std_basic_string_char___Iterator {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_std_basic_string_char___Iterator::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_sentinel_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_5);
    std::cell::LazyCell::force(&*&raw const begin_6);
    std::cell::LazyCell::force(&*&raw const end_7);
    std::cell::LazyCell::force(&*&raw const size_8);
    std::cell::LazyCell::force(&*&raw const empty_9);
    std::cell::LazyCell::force(&*&raw const enable_view_10);
    std::cell::LazyCell::force(&*&raw const enable_view_11);
    std::cell::LazyCell::force(&*&raw const cbegin_12);
    std::cell::LazyCell::force(&*&raw const cend_13);
    std::cell::LazyCell::force(&*&raw const advance_14);
    std::cell::LazyCell::force(&*&raw const distance_15);
    std::cell::LazyCell::force(&*&raw const prev_16);
    std::cell::LazyCell::force(&*&raw const find_if_18);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_noop_promise_19);
    std::cell::LazyCell::force(&*&raw const __is_span_21);
    std::cell::LazyCell::force(&*&raw const empty_22);
    std::cell::LazyCell::force(&*&raw const _S_arity_29);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_30);
    std::cell::LazyCell::force(&*&raw const filter_31);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_33);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_34);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_35);
    std::cell::LazyCell::force(&*&raw const __is_repeat_view_36);
    std::cell::LazyCell::force(&*&raw const _S_arity_37);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_38);
    std::cell::LazyCell::force(&*&raw const take_39);
    std::cell::LazyCell::force(&*&raw const elements_40);
    std::cell::LazyCell::force(&*&raw const elements_41);
    std::cell::LazyCell::force(&*&raw const adjacent_42);
    std::cell::LazyCell::force(&*&raw const adjacent_transform_43);
}
