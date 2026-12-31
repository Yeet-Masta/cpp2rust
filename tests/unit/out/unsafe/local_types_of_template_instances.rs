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
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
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
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
    }
}
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); (&raw mut (*this).callable_).write(std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20_ ( RvalueRef ::bind ( f ) , ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); (&raw mut (*this).callable_).write(std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__2 ( RvalueRef ::bind ( f ) , ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub unsafe fn constructor_5_3(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); (&raw mut (*this).callable_).write(std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__3 ( RvalueRef ::bind ( f ) , ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub unsafe fn constructor_5_4(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); (&raw mut (*this).callable_).write(std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__4 ( RvalueRef ::bind ( f ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { callable_ : *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ >>, ) { let other = (other.as_ptr() as *const std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ ); (&raw mut (*this).callable_).write(std::ptr::null_mut() ); if ! ( ( ( * other ) . callable_ ).is_null() ) { ( * this ) . callable_ = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
} } pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ >, ) { let other = (other.as_ptr() as *mut std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ ); (&raw mut (*this).callable_).write(( * other ) . callable_ ); ( * other ) . callable_ = std::ptr::null_mut() ;
} pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *const std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); if ( ( * this ) . callable_ ).is_null() { std::process::abort() ;
} std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual ( LvalueRef::bind(&raw mut ( * ( * this ) . callable_ ) ) , LvalueRef ::bind ( args ) , ) ;
return ;
;
} unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20_ ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__2 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__3 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__4 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} }
impl Destructible for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ ); { let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} }
impl std_function_int____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        (&raw mut (*this).callable_).write(std_function_int____::make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int____ {
    callable_: *mut std___cpp2rust_callable_base_int_,
}
impl std_function_int____ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_function_int____);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
    }
    unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_(
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_);
    }
}
impl Destructible for std_function_int____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_double____ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        (&raw mut (*this).callable_).write(std_function_double____::make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_double____ {
    callable_: *mut std___cpp2rust_callable_base_double_,
}
impl std_function_double____ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_function_double____);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
            &raw mut (*(*this).callable_),
        ));
    }
    unsafe fn make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_(
        f: RvalueRef<FnPtr<fn() -> f64>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double_);
    }
}
impl Destructible for std_function_double____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_double____);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub __vptr: VPtr<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable>, }
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, LvalueRef<Const<Vec<libc::c_char> >>) , pub clone: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , pub type_: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(c"St24__cpp2rust_callable_baseIvJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )).__vptr.get().call; __f(this, __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )).__vptr.get().clone; __f(this, ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )).__vptr.get().type_; __f(this, ) } }
impl Polymorphic for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) { let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __p = (__p as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); } unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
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
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_double_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_double_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_double_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_double_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_double_>) -> f64,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable =
        std___cpp2rust_callable_base_double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double_>(
                c"St24__cpp2rust_callable_baseIdJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() {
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
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) -> f64 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_double_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_double_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_double_);
        let __p = (__p as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_double_);
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_double_);
        (&raw mut (*this).__vptr)
            .write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , f_ : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(c"St19__cpp2rust_callableIZN2Ev2onIZNS0_4bindI1AEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSC_FvSB_EEUlSB_E_EEvSB_SC_EUlSB_E_vJSB_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); { ( * this ) . f_ .call ( LvalueRef ::bind ( args ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); return LvalueRef ::bind ( ((type_info_of_0 ( c"ZN2Ev2onIZNS_4bindI1AEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSB_FvSA_EEUlSA_E_EEvSA_SB_EUlSA_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , f_ : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(c"St19__cpp2rust_callableIZN2Ev2onIZNS0_4bindI1BEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSC_FvSB_EEUlSB_E_EEvSB_SC_EUlSB_E_vJSB_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ), __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); { ( * this ) . f_ .call ( LvalueRef ::bind ( args ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); return LvalueRef ::bind ( ((type_info_of_0 ( c"ZN2Ev2onIZNS_4bindI1BEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSB_FvSA_EEUlSA_E_EEvSA_SB_EUlSA_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , f_ : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(c"St19__cpp2rust_callableIZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlSA_E_vJSA_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ), __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); { ( * this ) . f_ .call ( LvalueRef ::bind ( args ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); return LvalueRef ::bind ( ((type_info_of_0 ( c"ZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlS9_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , f_ : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(c"St19__cpp2rust_callableIZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlSA_E_vJSA_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>, __a0: LvalueRef<Const<Vec<libc::c_char> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ), __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>>, )  -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ), __base) as *const std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); { ( * this ) . f_ .call ( LvalueRef ::bind ( args ) , ) ;
return ;
;
} } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >::zero_init())); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); return LvalueRef ::bind ( ((type_info_of_0 ( c"ZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlS9_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 ); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    pub __base: std___cpp2rust_callable_base_int_,
    f_: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable = std___cpp2rust_callable_base_int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(c"St19__cpp2rust_callableIZ7counterIiEDavEUlvE_iJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ), __base) as *mut std___cpp2rust_callable_base_int_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>>,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ), __base) as *const std___cpp2rust_callable_base_int_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ ), __base) as *const std___cpp2rust_callable_base_int_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_int_>
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
    ) -> *mut std___cpp2rust_callable_base_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_)
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>
    for std___cpp2rust_callable_base_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_int_,
    ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn() -> i32>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn() -> i32>);
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        std___cpp2rust_callable_base_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        {
            return (*this).f_.call();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_int_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z7counterIiEDavEUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ );
        std___cpp2rust_callable_base_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    pub __base: std___cpp2rust_callable_base_double_,
    f_: FnPtr<fn() -> f64>,
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable = std___cpp2rust_callable_base_double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(c"St19__cpp2rust_callableIZ7counterIdEDavEUlvE_dJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ )), ) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double_ ), std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ )), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) -> f64 {
        std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ), __base) as *mut std___cpp2rust_callable_base_double_ )), )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>>,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        std___cpp2rust_callable_base_double_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ), __base) as *const std___cpp2rust_callable_base_double_ )), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ ), __base) as *const std___cpp2rust_callable_base_double_ )), )
    }
}
impl Upcast<std___cpp2rust_callable_base_double_>
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
    ) -> *mut std___cpp2rust_callable_base_double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_)
    }
}
impl
    Downcast<
        std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
    > for std___cpp2rust_callable_base_double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_callable_base_double_,
    ) -> *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_
    {
        (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base) as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ )
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn() -> f64>>>) {
        let f = (f.as_ptr() as *const FnPtr<fn() -> f64>);
        std___cpp2rust_callable_base_double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> f64>);
        std___cpp2rust_callable_base_double_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>) -> f64 {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        {
            return (*this).f_.call();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_callable_base_double_ {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_double_);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        return LvalueRef::bind(
            ((type_info_of_0(c"Z7counterIdEDavEUlvE_".as_ptr())).as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        std___cpp2rust_callable_base_double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ );
        std___cpp2rust_callable_base_double_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Pointer = *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Reference = LvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Pointer = *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}pub unsafe fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_2_1(__p, ( * args_1 ) , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) );
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>, args: RvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) );
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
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
pub unsafe fn __cpp2rust_copied_5(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> >>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> );
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = ( * this ) . __node_ ; __cpp2rust_delete_4 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let key = (key.as_ptr() as *const Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write((( * key ) ).clone() ) ;
Constructor::construct((&raw mut (*&raw mut (*this).value).1), ()) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub __base : std___cpp2rust_tree_link , pub value : (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) , }
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
pub unsafe fn __cpp2rust_tree_next_10(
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
pub unsafe fn __cpp2rust_tree_previous_11(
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
pub unsafe fn __cpp2rust_tree_replace_12(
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
pub unsafe fn __cpp2rust_tree_rotate_left_13(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_14(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_12(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_15(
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
                __cpp2rust_tree_rotate_left_13(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_14(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_14(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_13(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) ) . value as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_10 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Pointer = *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Reference = LvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Pointer = *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { header_ : *mut std___cpp2rust_tree_link , size_ : usize , compare_ : std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ , allocator_ : CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)> , }
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_5 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); __cpp2rust_delete_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref______ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_11 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_15 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref_______ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref_______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref______ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_vector_std_function_void__const_std_basic_string_char__ref_____value_compare
{
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___std_vector_std_function_void__const_std_basic_string_char__ref_____value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ ) -> *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______  { (derived_ptr!(__p, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______, __base) as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_3, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::__try_emplace_12_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_4: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  = ( { temporary!(__tmp_4 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_4 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
impl std_shared_ptr_std_function_int_____ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_function_int____) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_std_function_int_____::__new_block_40_class_std_function_int__void__(
                p, FalseType,
            ),
        );
        std_shared_ptr_std_function_int_____::__share_this_44_class_std_function_int__void__(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_function_int_____ {
    pointer_: *mut std_function_int____,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_function_int_____ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_function_int____> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_function_int_____);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_class_std_function_int__void__(
        mut p: *mut std_function_int____,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_function_int____>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_function_int_____ = Box::leak(
                            Box::new(<std___pointer_block_std_function_int_____>::zero_init()),
                        );
                        std___pointer_block_std_function_int_____::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std_function_int__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_function_int____,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_int_____);
    }
    unsafe fn __share_this_44_class_std_function_int__void__(
        this: LvalueRef<Self>,
        mut p: *mut std_function_int____,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_int_____);
        std_shared_ptr_std_function_int_____::__share_43_class_std_function_int__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_function_int_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_int_____);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_function_double_____ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std_function_double____) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_function_double_____::__new_block_40_class_std_function_double__void__ ( p , FalseType , ) );
        std_shared_ptr_std_function_double_____::__share_this_44_class_std_function_double__void__(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_function_double_____ {
    pointer_: *mut std_function_double____,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_function_double_____ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_function_double____> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_function_double_____);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_class_std_function_double__void__(
        mut p: *mut std_function_double____,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std_function_double____>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_function_double_____ = Box::leak(
                            Box::new(<std___pointer_block_std_function_double_____>::zero_init()),
                        );
                        std___pointer_block_std_function_double_____::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std_function_double__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_function_double____,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_double_____);
    }
    unsafe fn __share_this_44_class_std_function_double__void__(
        this: LvalueRef<Self>,
        mut p: *mut std_function_double____,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_double_____);
        std_shared_ptr_std_function_double_____::__share_43_class_std_function_double__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_function_double_____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_function_double_____);
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
pub struct std___pointer_block_std_function_int_____ {
    pub __base: std___control_block,
    pointer_: *mut std_function_int____,
}
impl std___pointer_block_std_function_int_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_function_int_____>(
            c"St15__pointer_blockISt8functionIFivEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_int_____, __base)
                as *mut std___pointer_block_std_function_int_____);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_function_int_____>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_int_____, __base)
                as *mut std___pointer_block_std_function_int_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_int_____, __base)
                as *mut std___pointer_block_std_function_int_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_function_int_____::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_function_int_____,
                    __base
                ) as *mut std___pointer_block_std_function_int_____),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_function_int_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_function_int_____),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_function_int_____ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_function_int_____,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_function_int_____> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_function_int_____ {
        (derived_ptr!(__p, std___pointer_block_std_function_int_____, __base)
            as *mut std___pointer_block_std_function_int_____)
    }
}
impl Polymorphic for std___pointer_block_std_function_int_____ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_function_int_____,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_function_int_____ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_function_int_____) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_function_int_____ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_function_int_____>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_function_int_____);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_function_int_____ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_function_int____) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_function_int_____);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_function_int_____>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_function_int_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_function_int_____>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_function_int_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_function_double_____ {
    pub __base: std___control_block,
    pointer_: *mut std_function_double____,
}
impl std___pointer_block_std_function_double_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_function_double_____>(
            c"St15__pointer_blockISt8functionIFdvEEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_double_____, __base)
                as *mut std___pointer_block_std_function_double_____);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_function_double_____>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_double_____, __base)
                as *mut std___pointer_block_std_function_double_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_function_double_____, __base)
                as *mut std___pointer_block_std_function_double_____);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_function_double_____::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_function_double_____,
                    __base
                ) as *mut std___pointer_block_std_function_double_____),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_function_double_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_function_double_____),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_function_double_____ {
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_function_double_____,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_function_double_____> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_function_double_____ {
        (derived_ptr!(__p, std___pointer_block_std_function_double_____, __base)
            as *mut std___pointer_block_std_function_double_____)
    }
}
impl Polymorphic for std___pointer_block_std_function_double_____ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_function_double_____,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_function_double_____ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_function_double_____) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_function_double_____ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_function_double_____>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_function_double_____);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_function_double_____ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_function_double____) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_function_double_____);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_function_double_____>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_function_double_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_function_double_____>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_function_double_____);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std_function_int_____ {}
impl std_shared_ptr_std_function_double_____ {}
pub unsafe fn make_shared_17(
    __return: *mut std_shared_ptr_std_function_int_____,
    args: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let args = (args.as_ptr() as *mut FnPtr<fn() -> i32>);
    let mut p: *mut std_function_int____ = {
        let __p: *mut std_function_int____ =
            Box::leak(Box::new(<std_function_int____>::zero_init()));
        std_function_int____::constructor_5_1(__p, RvalueRef::bind(args));
        __p
    };
    std_shared_ptr_std_function_int_____::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_18(
    __return: *mut std_shared_ptr_std_function_double_____,
    args: RvalueRef<FnPtr<fn() -> f64>>,
) {
    let args = (args.as_ptr() as *mut FnPtr<fn() -> f64>);
    let mut p: *mut std_function_double____ = {
        let __p: *mut std_function_double____ =
            Box::leak(Box::new(<std_function_double____>::zero_init()));
        std_function_double____::constructor_5_1(__p, RvalueRef::bind(args));
        __p
    };
    std_shared_ptr_std_function_double_____::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__In {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L_ {
    pub v: L_19,
    pub in_: Holder_L__In,
}
impl Holder_L_ {
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Holder_L_);
        L_19::name(LvalueRef::bind(&raw const (*this).v), __return);
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__In_2 {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__2 {
    pub v: L_20,
    pub in_: Holder_L__In_2,
}
impl Holder_L__2 {
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Holder_L__2);
        L_20::name(LvalueRef::bind(&raw const (*this).v), __return);
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__In_3 {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__3 {
    pub v: L_21,
    pub in_: Holder_L__In_3,
}
impl Holder_L__3 {
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Holder_L__3);
        L_21::name(LvalueRef::bind(&raw const (*this).v), __return);
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__In_4 {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_L__4 {
    pub v: L_22,
    pub in_: Holder_L__In_4,
}
impl Holder_L__4 {
    pub unsafe fn who(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const Holder_L__4);
        L_22::name(LvalueRef::bind(&raw const (*this).v), __return);
        return;
    }
}
pub unsafe fn f_23(__return: *mut Vec<libc::c_char>) {
    let mut h: Holder_L__3 = <Holder_L__3>::default();
    h.in_.k = 3;
    object!(v, (CxxVector<L_21>), |v| Constructor::construct(
        (v),
        ((2_usize),)
    ));
    __return.write({
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __s = ({
                let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                Holder_L__3::who(LvalueRef::bind(&raw const h), &raw mut __v);
                __v
            });
            __s.append_chars(
                (*temporary!(
                    __tmp_6 = ((h.in_.k as usize).wrapping_add((v).size()) as u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            __s
        }
    });
    return;
}
pub unsafe fn f_24(__return: *mut Vec<libc::c_char>) {
    let mut h: Holder_L__4 = <Holder_L__4>::default();
    h.in_.k = 3;
    object!(v, (CxxVector<L_22>), |v| Constructor::construct(
        (v),
        ((2_usize),)
    ));
    __return.write({
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __s = ({
                let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                Holder_L__4::who(LvalueRef::bind(&raw const h), &raw mut __v);
                __v
            });
            __s.append_chars(
                (*temporary!(
                    __tmp_8 = ((h.in_.k as usize).wrapping_add((v).size()) as u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            __s
        }
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct L_21 {
    pub x: i32,
}
impl L_21 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const L_21);
        __return.write({
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s =
                    ::std::slice::from_raw_parts((c"f".as_ptr()), libc::strlen((c"f".as_ptr())))
                        .to_vec();
                __s.extend_from_slice(
                    (&(*temporary!(
                        __tmp_5 = (::std::mem::size_of::<i32>() as u64)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))),
                );
                __s
            }
        });
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct L_22 {
    pub x: f64,
}
impl L_22 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const L_22);
        __return.write({
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s =
                    ::std::slice::from_raw_parts((c"f".as_ptr()), libc::strlen((c"f".as_ptr())))
                        .to_vec();
                __s.extend_from_slice(
                    (&(*temporary!(
                        __tmp_7 = (::std::mem::size_of::<f64>() as u64)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))),
                );
                __s
            }
        });
        return;
    }
}
pub unsafe fn g_25(__return: *mut Vec<libc::c_char>) {
    {
        temporary!(__tmp_9: Holder_L_ = ZeroInitialization::zero_init());
        Holder_L_::who(
            LvalueRef::bind(&(*(temporary!(__tmp_9 = <Holder_L_>::default())))),
            __return,
        )
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct L_19 {
    __empty: u8,
}
impl L_19 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const L_19);
        __return.write(
            std::slice::from_raw_parts(
                (c"g".as_ptr()),
                (0..).take_while(|&i| *(c"g".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct L_20 {
    __empty: u8,
}
impl L_20 {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const L_20);
        __return.write(
            std::slice::from_raw_parts(
                (c"anon".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"anon".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Ev { pub h : std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ , }
impl Ev {
    pub unsafe fn fire(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        {
            let __range1 : *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> = & mut ( * ((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . h ) , LvalueRef ::bind ( n ) , ) ).as_ptr() as *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> ) ) ;
            let mut __begin1 : RandomAccessIterator<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> = (( * __range1 ) ).begin() ;
            let mut __end1 : RandomAccessIterator<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> = (( * __range1 ) ).end() ;
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let f : *mut std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ ) ) ;
                std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ :: operator_call ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( a ) , ) ;
            }
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_1(&raw mut (*this).h) ;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ev>>) {
        let _a0 = (_a0.as_ptr() as *const Ev);
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(&raw mut (*this).h, LvalueRef::bind(& ( * _a0 ) . h )) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ev>) {
        let _a0 = (_a0.as_ptr() as *mut Ev);
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_4(&raw mut (*this).h, RvalueRef::bind(& mut ( * _a0 ) . h )) ;
    }
    pub unsafe fn on_1_class__lambda_at_local_types_of_template_instances_cpp_88_13_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_11: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ = ZeroInitialization::zero_init());
            CxxVector::push_back((((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . h ) , LvalueRef ::bind ( n ) , ) ).as_ptr() as *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> ) ).bind_lvalue(), (temporary!(__tmp_10, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_3(&raw mut __tmp_10, RvalueRef::bind(temporary!(__tmp_11 = lambda! ( { let f : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = f .copy_from() ;
} , | a: LvalueRef<Const<Vec<libc::c_char> >>, | { let a = (a.as_ptr() as *const Vec<libc::c_char> ); f .call ( LvalueRef ::bind ( a ) , ) ;
} ) ) )) )).bind_rvalue())
        };
    }
    pub unsafe fn on_1_class__lambda_at_local_types_of_template_instances_cpp_89_13_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_13: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_12: std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ = ZeroInitialization::zero_init());
            CxxVector::push_back((((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . h ) , LvalueRef ::bind ( n ) , ) ).as_ptr() as *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> ) ).bind_lvalue(), (temporary!(__tmp_12, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_4(&raw mut __tmp_12, RvalueRef::bind(temporary!(__tmp_13 = lambda! ( { let f : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = f .copy_from() ;
} , | a: LvalueRef<Const<Vec<libc::c_char> >>, | { let a = (a.as_ptr() as *const Vec<libc::c_char> ); f .call ( LvalueRef ::bind ( a ) , ) ;
} ) ) )) )).bind_rvalue())
        };
    }
    pub unsafe fn on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_15: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_14: std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ = ZeroInitialization::zero_init());
            CxxVector::push_back((((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . h ) , LvalueRef ::bind ( n ) , ) ).as_ptr() as *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> ) ).bind_lvalue(), (temporary!(__tmp_14, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_1(&raw mut __tmp_14, RvalueRef::bind(temporary!(__tmp_15 = lambda! ( { let f : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = f .copy_from() ;
} , | a: LvalueRef<Const<Vec<libc::c_char> >>, | { let a = (a.as_ptr() as *const Vec<libc::c_char> ); f .call ( LvalueRef ::bind ( a ) , ) ;
} ) ) )) )).bind_rvalue())
        };
    }
    pub unsafe fn on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11__2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_17: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ = ZeroInitialization::zero_init());
            CxxVector::push_back((((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . h ) , LvalueRef ::bind ( n ) , ) ).as_ptr() as *mut CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> ) ).bind_lvalue(), (temporary!(__tmp_16, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_2(&raw mut __tmp_16, RvalueRef::bind(temporary!(__tmp_17 = lambda! ( { let f : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,)> = f .copy_from() ;
} , | a: LvalueRef<Const<Vec<libc::c_char> >>, | { let a = (a.as_ptr() as *const Vec<libc::c_char> ); f .call ( LvalueRef ::bind ( a ) , ) ;
} ) ) )) )).bind_rvalue())
        };
    }
    pub unsafe fn bind_2_struct_A(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut o: *mut A,
        mut m: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<A>, LvalueRef<Const<Vec<libc::c_char>>>)>,
        >,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11_(
            LvalueRef::bind(this),
            LvalueRef::bind(n),
            lambda!(
                {
                    let o: *mut A = o;
                    let m: MemberFunctionPointer<
                        Option<unsafe fn(LvalueRef<A>, LvalueRef<Const<Vec<libc::c_char>>>)>,
                    > = m;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>| {
                    let a = (a.as_ptr() as *const Vec<libc::c_char>);
                    m.call(LvalueRef::bind(&mut (*o)), LvalueRef::bind(a));
                }
            ),
        );
    }
    pub unsafe fn bind_2_struct_B(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<libc::c_char>>>,
        mut o: *mut B,
        mut m: MemberFunctionPointer<
            Option<unsafe fn(LvalueRef<B>, LvalueRef<Const<Vec<libc::c_char>>>)>,
        >,
    ) {
        let this = (this.as_ptr() as *mut Ev);
        let n = (n.as_ptr() as *const Vec<libc::c_char>);
        Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11__2(
            LvalueRef::bind(this),
            LvalueRef::bind(n),
            lambda!(
                {
                    let o: *mut B = o;
                    let m: MemberFunctionPointer<
                        Option<unsafe fn(LvalueRef<B>, LvalueRef<Const<Vec<libc::c_char>>>)>,
                    > = m;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>| {
                    let a = (a.as_ptr() as *const Vec<libc::c_char>);
                    m.call(LvalueRef::bind(&mut (*o)), LvalueRef::bind(a));
                }
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub n: i32,
}
impl A {
    pub unsafe fn hit(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = (this.as_ptr() as *mut A);
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        (*this).n = (((*this).n as usize).wrapping_add(((*s).len() - 1))) as i32;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { n: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub s: Vec<libc::c_char>,
}
impl B {
    pub unsafe fn hit(this: LvalueRef<Self>, x: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = (this.as_ptr() as *mut B);
        let x = (x.as_ptr() as *const Vec<libc::c_char>);
        {
            ((*this).s).append_chars((*x).chars());
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = (_a0.as_ptr() as *mut B);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Apply_2_ {
    __empty: u8,
}
impl Apply_2_ {
    pub unsafe fn run_1_class__lambda_at_local_types_of_template_instances_cpp_93_30_(
        mut f: FnPtr<fn(i32) -> i32>,
    ) -> i32 {
        return f.call(2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Apply_3_ {
    __empty: u8,
}
impl Apply_3_ {
    pub unsafe fn run_1_class__lambda_at_local_types_of_template_instances_cpp_94_30_(
        mut f: FnPtr<Generic>,
    ) -> i32 {
        return f.spec::<fn(i32) -> i32>(0).call(3);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair2_long__1__2_ {
    __empty: u8,
}
impl Pair2_long__1__2_ {
    pub unsafe fn get() -> i64 {
        return ((1_i64) + (2_i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair2_char___a_____x01__ {
    __empty: u8,
}
impl Pair2_char___a_____x01__ {
    pub unsafe fn get() -> libc::c_char {
        return (((('a' as libc::c_char) as i32) + (('\x01' as libc::c_char) as i32))
            as libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Reg {
    __empty: u8,
}
impl Reg {
    pub unsafe fn call_1_targ(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Reg);
        return (Some(dbl_26 as unsafe fn(i32) -> i32)).unwrap()(x);
    }
    pub unsafe fn call_1_targ_2(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut Reg);
        return (Some(neg_27 as unsafe fn(i32) -> i32)).unwrap()(x);
    }
    pub unsafe fn s_2_targ(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *mut Reg);
        __return.write(
            std::slice::from_raw_parts(
                ((*libcc2rs::LazyStatic::get(&raw mut P1_28)).as_ptr()),
                (0..)
                    .take_while(|&i| {
                        *((*libcc2rs::LazyStatic::get(&raw mut P1_28)).as_ptr()).add(i) != 0
                    })
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn s_2_targ_2(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *mut Reg);
        __return.write(
            std::slice::from_raw_parts(
                ((*libcc2rs::LazyStatic::get(&raw mut P2_29)).as_ptr()),
                (0..)
                    .take_while(|&i| {
                        *((*libcc2rs::LazyStatic::get(&raw mut P2_29)).as_ptr()).add(i) != 0
                    })
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
}
pub unsafe fn dbl_26(mut x: i32) -> i32 {
    return ((2) * (x));
}
pub unsafe fn neg_27(mut x: i32) -> i32 {
    return -x;
}
pub static mut P1_28: libcc2rs::LazyStatic<[libc::c_char; 3]> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::transmute(*b"p1\0") });
pub static mut P2_29: libcc2rs::LazyStatic<[libc::c_char; 3]> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::transmute(*b"p2\0") });
pub unsafe fn counter_30(__return: *mut std_shared_ptr_std_function_int_____) {
    {
        temporary!(__tmp_18: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_18 = lambda!(
                    {
                        let c: i32 = 0_i32;
                    },
                    || -> i32 {
                        return {
                            c += 1;
                            c
                        };
                    }
                )
            );
            make_shared_17(__return, RvalueRef::bind(&mut __tmp_18))
        })
    };
    return;
}
pub unsafe fn counter_31(__return: *mut std_shared_ptr_std_function_double_____) {
    {
        temporary!(__tmp_19: FnPtr<fn() -> f64 > = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_19 = lambda!(
                    {
                        let c: f64 = 0_f64;
                    },
                    || -> f64 {
                        return {
                            c += 1_f64;
                            c
                        };
                    }
                )
            );
            make_shared_18(__return, RvalueRef::bind(&mut __tmp_19))
        })
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: Holder_L__2 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(__tmp_23, f_23(&raw mut __tmp_23,)))),
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_22,) => {
                    (*__tmp_22).put_str(&string_bytes(
                        (&(*temporary!(__tmp_24, f_24(&raw mut __tmp_24,)))),
                    ));
                    &raw mut (*__tmp_22)
                }
            } as *mut Stream),)
            {
                (__tmp_21,) => {
                    (*__tmp_21).put_str(&string_bytes(
                        (&(*temporary!(__tmp_25, g_25(&raw mut __tmp_25,)))),
                    ));
                    &raw mut (*__tmp_21)
                }
            } as *mut Stream),)
            {
                (__tmp_20,) => {
                    (*__tmp_20).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_26,
                            Holder_L__2::who(
                                LvalueRef::bind(
                                    &(*(temporary!(__tmp_27 = <Holder_L__2>::default())))
                                ),
                                &raw mut __tmp_26,
                            )
                        ))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(e, Ev::constructor_1());
    let mut a: A = <A>::default();
    object!(b, B::constructor_1());
    {
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_28 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Ev::bind_2_struct_A(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_28),
                (&mut a as *mut A),
                MemberFunctionPointer::new(Some(
                    A::hit as unsafe fn(LvalueRef<A>, LvalueRef<Const<Vec<libc::c_char>>>),
                )),
            )
        })
    };
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_29 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Ev::bind_2_struct_B(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_29),
                (&mut b as *mut B),
                MemberFunctionPointer::new(Some(
                    B::hit as unsafe fn(LvalueRef<B>, LvalueRef<Const<Vec<libc::c_char>>>),
                )),
            )
        })
    };
    let mut z: i32 = 0;
    {
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_30 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_88_13_(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_30),
                lambda!(
                    {
                        let z: *mut i32 = &mut z;
                    },
                    |_a0: LvalueRef<Const<Vec<libc::c_char>>>| {
                        let _a0 = (_a0.as_ptr() as *const Vec<libc::c_char>);
                        (*z).prefix_inc();
                    }
                ),
            )
        })
    };
    {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_31 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_89_13_(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_31),
                lambda!(
                    {
                        let z: *mut i32 = &mut z;
                    },
                    |s: LvalueRef<Const<Vec<libc::c_char>>>| {
                        let s = (s.as_ptr() as *const Vec<libc::c_char>);
                        (*z) += ((((&(*s))[(0_usize)] as i32) == (('h' as libc::c_char) as i32))
                            as i32);
                    }
                ),
            )
        })
    };
    {
        temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_32 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            temporary!(
                __tmp_33 = std::slice::from_raw_parts(
                    (c"hey".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"hey".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            Ev::fire(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_32),
                LvalueRef::bind(&mut __tmp_33),
            )
        })
    };
    {
        temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_34 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            temporary!(
                __tmp_35 = std::slice::from_raw_parts(
                    (c"yo".as_ptr()),
                    (0..).take_while(|&i| *(c"yo".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Ev::fire(
                LvalueRef::bind(&raw mut e),
                LvalueRef::bind(&mut __tmp_34),
                LvalueRef::bind(&mut __tmp_35),
            )
        })
    };
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((a.n));
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&b.s)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((z));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        match ((match ((match (({
            let mut __tmp_39 = {
                Apply_2_::run_1_class__lambda_at_local_types_of_template_instances_cpp_93_30_(
                    FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                        unsafe {
                            return ((x) * (2));
                        }
                    }),
                )
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_39));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_38,) => {
                (*__tmp_38).put(
                    (Apply_3_::run_1_class__lambda_at_local_types_of_template_instances_cpp_94_30_(
                        lambda!(Generic, {}, |mut x: i32| -> i32 {
                            return ((x) + (1));
                        }),
                    )),
                );
                &raw mut (*__tmp_38)
            }
        } as *mut Stream),)
        {
            (__tmp_37,) => {
                (*__tmp_37).put((Pair2_long__1__2_::get()));
                &raw mut (*__tmp_37)
            }
        } as *mut Stream),)
        {
            (__tmp_36,) => {
                (*__tmp_36).put((Pair2_char___a_____x01__::get()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut r: Reg = <Reg>::default();
    {
        temporary!(__tmp_44: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match ((match (({
                let mut __tmp_43 = { Reg::call_1_targ(LvalueRef::bind(&raw mut r), 4) };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_43));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_42,) => {
                    (*__tmp_42).put((Reg::call_1_targ_2(LvalueRef::bind(&raw mut r), 4)));
                    &raw mut (*__tmp_42)
                }
            } as *mut Stream),)
            {
                (__tmp_41,) => {
                    (*__tmp_41).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_44,
                            Reg::s_2_targ(LvalueRef::bind(&raw mut r), &raw mut __tmp_44,)
                        ))),
                    ));
                    &raw mut (*__tmp_41)
                }
            } as *mut Stream),)
            {
                (__tmp_40,) => {
                    (*__tmp_40).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_45,
                            Reg::s_2_targ_2(LvalueRef::bind(&raw mut r), &raw mut __tmp_45,)
                        ))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(
        c,
        (std_shared_ptr_std_function_int_____),
        |c| counter_30(c,)
    );
    object!(
        d,
        (std_shared_ptr_std_function_double_____),
        |d| counter_31(d,)
    );
    std_function_int____::operator_call(LvalueRef::bind(
        &raw const (*((std_shared_ptr_std_function_int_____::operator_deref(LvalueRef::bind(
            &raw const c,
        )))
        .as_ptr() as *mut std_function_int____)),
    ));
    {
        match (({
            let mut __tmp_47 = {
                std_function_int____::operator_call(LvalueRef::bind(
                    &raw const (*((std_shared_ptr_std_function_int_____::operator_deref(
                        LvalueRef::bind(&raw const c),
                    ))
                    .as_ptr() as *mut std_function_int____)),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_47));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_46,) => {
                (*__tmp_46).put(
                    (std_function_double____::operator_call(LvalueRef::bind(
                        &raw const (*((std_shared_ptr_std_function_double_____::operator_deref(
                            LvalueRef::bind(&raw const d),
                        ))
                        .as_ptr()
                            as *mut std_function_double____)),
                    ))),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn type_info_of_0(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_32 = (*libcc2rs::LazyStatic::get(&raw mut first_33));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_33)) = {
        let __p: *mut Node_32 = Box::leak(Box::new(<Node_32>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_33)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_33))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_32 {
    pub info: std_type_info,
    pub next: *mut Node_32,
}
static mut first_33: libcc2rs::LazyStatic<*mut Node_32> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<()> for L_21 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for L_22 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_4(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_3(__return, LvalueRef::bind(args )) ;
} }
impl CopyAssignable for std_function_double____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_int____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::copy_assign is never defined") } }
impl MoveAssignable for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::move_assign is never defined") } }
impl CopyAssignable for std_shared_ptr_std_function_double_____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_double_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_function_double_____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_double_____::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_function_int_____ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_function_int_____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_int_____::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut P1_28);
    libcc2rs::LazyStatic::get(&raw mut P2_29);
}
