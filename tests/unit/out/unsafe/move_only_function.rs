#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    object: LvalueRef<Const<Obj>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>);
    let object = (object.as_ptr() as *const Obj);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(object), (*args));
}
pub unsafe fn __invoke_1(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(f: LvalueRef<Quals>) -> i32 {
    let f = (f.as_ptr() as *mut Quals);
    {
        return Quals::operator_call_1(LvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_3(f: LvalueRef<Const<Quals>>) -> i32 {
    let f = (f.as_ptr() as *const Quals);
    {
        return Quals::operator_call_2(LvalueRef::bind(&raw const (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(f: RvalueRef<Quals>) -> i32 {
    let f = (f.as_ptr() as *mut Quals);
    {
        return Quals::operator_call_3(RvalueRef::bind(&raw mut (*f)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(
    f: LvalueRef<Const<Option<unsafe fn(i32) -> i32>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *const Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(f: LvalueRef<Option<unsafe fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(f: LvalueRef<Option<unsafe fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    args_1: LvalueRef<Const<Obj>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *const Obj);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            return __cpp2rust_invoke_memfun_ref_0(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(f: LvalueRef<Loud>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Loud);
    let args = (args.as_ptr() as *mut i32);
    {
        return Loud::operator_call(LvalueRef::bind(&raw const (*f)), (*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<FnPtr<fn(ParameterObject<Vec<libc::c_char>>) -> i32>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(ParameterObject<Vec<libc::c_char>>) -> i32>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_0 = std::mem::replace((&mut (*args)), vec![0]));
                (*f).call(ParameterObject::bind(&mut __tmp_0))
            })
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_move_only_callable_int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_move_only_callable_int_,
    ) {
        let this =
            (this.as_ptr() as *const std_default_delete_std___cpp2rust_move_only_callable_int__);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_move_only_callable_int_>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_move_only_callable_int_);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__int__ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_move_only_callable_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_move_only_callable_int__int_,
    ) {
        let this = (this.as_ptr()
            as *const std_default_delete_std___cpp2rust_move_only_callable_int__int__);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_move_only_callable_int__int_>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_move_only_callable_int__int_);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ {
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ );
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>())
                > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: u8,
}
impl std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , mut p : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *const std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(( ( ::std::mem::size_of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() ) > ( 0_usize ) ) , "sizeof(T) > 0"); ;
;
{ let __p = p ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} }
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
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
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut std___cpp2rust_move_only_callable_int_ , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ >, mut _a2: TrueType , ) { let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ ); (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_
{
    pub pointer_: *mut std___cpp2rust_move_only_callable_int_,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ ); let mut deleter : std_default_delete_std___cpp2rust_move_only_callable_int__ = <std_default_delete_std___cpp2rust_move_only_callable_int__ >::default() ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ ); let mut old : *mut std___cpp2rust_move_only_callable_int_ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_
{
    pub pointer_: *mut std___cpp2rust_move_only_callable_int__int_,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ ); let mut deleter : std_default_delete_std___cpp2rust_move_only_callable_int__int__ = <std_default_delete_std___cpp2rust_move_only_callable_int__int__ >::default() ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__int__ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ ); let mut old : *mut std___cpp2rust_move_only_callable_int__int_ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } pub unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ ); let other = (other.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ ); let mut p : *mut std___cpp2rust_move_only_callable_int__int_ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = ( * other ) . pointer_ ;
( * other ) . pointer_ = p ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_
{
    pub pointer_: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ ); let mut deleter : std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ = <std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ >::default() ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ ); let mut old : *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { pointer_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub pointer_ : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let mut deleter : std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ = <std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ ); let mut old : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn default() -> Self { unsafe { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pointer_ : std::ptr::null_mut() , } } } }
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
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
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
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ >, ) { let other = (other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_move_only_callable_int_ { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); return ( * this ) . data_ . pointer_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); return ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_move_only_callable_int_ { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); let mut p : *mut std___cpp2rust_move_only_callable_int_ = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int_ , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std___cpp2rust_move_only_callable_int_  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { pub unsafe fn operator_assign_12 ( this: LvalueRef<Self> , mut _a0 : *mut ::libc::c_void , ) -> LvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ > { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(this ) , std::ptr::null_mut() , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_move_only_callable_int__int_ { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); return ( * this ) . data_ . pointer_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); return ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__int_ , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ >, ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); let other = (other.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); ( { let _other: *mut std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_  = & mut ( * other ) . data_ ; std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__swap ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , LvalueRef ::bind ( _other ) , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std___cpp2rust_move_only_callable_int__int_  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ ); return ( * this ) . data_ . pointer_ ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ ); std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return ( * this ) . data_ . pointer_ ;
} pub unsafe fn reset ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , p , ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) { ( { let _p: *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) } ) ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
pub unsafe fn operator_eq_11(
    p: LvalueRef<Const<std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ >>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ );
    return ! ( std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::to_bool ( LvalueRef::bind(&raw const ( * p ) ) , ) ) ;
}
pub unsafe fn operator_eq_12(
    p: LvalueRef<Const<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ >>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ );
    return ! ( std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::to_bool ( LvalueRef::bind(&raw const ( * p ) ) , ) ) ;
}
pub unsafe fn make_unique_13(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
impl std_move_only_function_int____ {
    pub unsafe fn constructor_4_1(this: *mut Self, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {}
        std_move_only_function_int____::__set_1_class__lambda_at_move_only_function_cpp_29_38__class__lambda_at_move_only_function_cpp_29_38_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( f ) , ) ;
    }
}
impl std_move_only_function_int____ {
    pub unsafe fn constructor_4_2(this: *mut Self, f: RvalueRef<Quals>) {
        let f = (f.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {}
        std_move_only_function_int____::__set_1_struct_Quals_struct_Quals(
            LvalueRef::bind(this),
            RvalueRef::bind(f),
        );
    }
}
pub unsafe fn operator_eq_14(
    f: LvalueRef<Const<std_move_only_function_int____>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let f = (f.as_ptr() as *const std_move_only_function_int____);
    return !(std_move_only_function_int____::to_bool(LvalueRef::bind(&raw const (*f))));
}
static mut __accepts_15: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
static mut __accepts_19: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (false) && (false) });
static mut __accepts_23: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int____ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____ {
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_move_only_function_int____>) {
        let other = (other.as_ptr() as *mut std_move_only_function_int____);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_6(&raw mut (*this).__callable_, RvalueRef::bind(& mut ( * other ) . __callable_ )) ;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_move_only_function_int____);
        return !({
            let _p: *const std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___  = & ( * this ) . __callable_ ;
            operator_eq_11(LvalueRef::bind(_p), std::ptr::null_mut())
        });
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut std_move_only_function_int____);
        return std___cpp2rust_move_only_callable_int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , ) ;
    }
    unsafe fn __set_1_class__lambda_at_move_only_function_cpp_29_38__class__lambda_at_move_only_function_cpp_29_38_(
        this: LvalueRef<Self>,
        init: RvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_move_only_function_int____);
        let init = (init.as_ptr() as *mut FnPtr<fn() -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ >::zero_init())); std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int_ ) , ) ;
    }
    unsafe fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = (this.as_ptr() as *mut std_move_only_function_int____);
        let init = (init.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int_ ) , ) ;
    }
}
impl std_move_only_function_int____const_ {
    pub unsafe fn constructor_4_1(this: *mut Self, f: RvalueRef<Quals>) {
        let f = (f.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {}
        std_move_only_function_int____const_::__set_1_struct_Quals_struct_Quals(
            LvalueRef::bind(this),
            RvalueRef::bind(f),
        );
    }
}
static mut __accepts_27: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int____const_ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____const_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_move_only_function_int____const_);
        return std___cpp2rust_move_only_callable_int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , ) ;
    }
    unsafe fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = (this.as_ptr() as *mut std_move_only_function_int____const_);
        let init = (init.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int_ ) , ) ;
    }
}
impl std_move_only_function_int____refref_ {
    pub unsafe fn constructor_4_1(this: *mut Self, f: RvalueRef<Quals>) {
        let f = (f.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {}
        std_move_only_function_int____refref_::__set_1_struct_Quals_struct_Quals(
            LvalueRef::bind(this),
            RvalueRef::bind(f),
        );
    }
}
static mut __accepts_31: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int____refref_ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____refref_ {
    pub unsafe fn operator_call(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut std_move_only_function_int____refref_);
        return std___cpp2rust_move_only_callable_int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , ) ;
    }
    unsafe fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = (this.as_ptr() as *mut std_move_only_function_int____refref_);
        let init = (init.as_ptr() as *mut Quals);
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int_ ) , ) ;
    }
}
impl std_move_only_function_int__int__const_noexcept_ {
    pub unsafe fn constructor_4_1(this: *mut Self, f: Option<unsafe fn(i32) -> i32>) {
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {
            if (f).is_none() {
                return;
            }
        }
        std_move_only_function_int__int__const_noexcept_::__set_1_int__ptr__int__noexcept_int__ref__int__noexcept ( LvalueRef::bind(this ) , f , ) ;
    }
}
static mut __accepts_34: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int__int__const_noexcept_ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ , }
impl std_move_only_function_int__int__const_noexcept_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *const std_move_only_function_int__int__const_noexcept_);
        return std___cpp2rust_move_only_callable_int__int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , args , ) ;
    }
    unsafe fn __set_1_int__ptr__int__noexcept_int__ref__int__noexcept(
        this: LvalueRef<Self>,
        init: Option<unsafe fn(i32) -> i32>,
    ) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__const_noexcept_);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::constructor_1_1(__p, Tag::new() , init ) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) , ) ;
    }
}
impl std_move_only_function_int__int__ {
    pub unsafe fn constructor_4_1(this: *mut Self, f: LvalueRef<Option<unsafe fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {
            if (*f).is_none() {
                return;
            }
        }
        std_move_only_function_int__int__::__set_1_int__ptr__int__int__ptrref__int_(
            LvalueRef::bind(this),
            LvalueRef::bind(f),
        );
    }
}
impl std_move_only_function_int__int__ {
    pub unsafe fn constructor_4_2(this: *mut Self, f: RvalueRef<Option<unsafe fn(i32) -> i32>>) {
        let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {
            if (*f).is_none() {
                return;
            }
        }
        std_move_only_function_int__int__::__set_1_int__ptr__int__noexcept_int__ptr__int__noexcept(
            LvalueRef::bind(this),
            RvalueRef::bind(f),
        );
    }
}
impl std_move_only_function_int__int__ {
    pub unsafe fn constructor_5_3(this: *mut Self, mut _a0: Tag<Loud>) {
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(&raw mut (*this).__callable_) ;
        std_move_only_function_int__int__::__set_1_struct_Loud(LvalueRef::bind(this));
    }
}
static mut __accepts_38: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
static mut __accepts_42: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
static mut __accepts_46: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (false) && (false) });
static mut __accepts_50: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int__int__ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ , }
impl std_move_only_function_int__int__ {
    pub unsafe fn operator_assign_8(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_move_only_function_int__int__> {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_assign_12 ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , std::ptr::null_mut() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_move_only_function_int__int__);
        return !({
            let _p: *const std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___  = & ( * this ) . __callable_ ;
            operator_eq_12(LvalueRef::bind(_p), std::ptr::null_mut())
        });
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        return std___cpp2rust_move_only_callable_int__int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , args , ) ;
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_move_only_function_int__int__>) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        let other = (other.as_ptr() as *mut std_move_only_function_int__int__);
        ({
            let _other: *mut std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___  = & mut ( * other ) . __callable_ ;
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::swap ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , LvalueRef ::bind ( _other ) , )
        });
    }
    unsafe fn __set_1_int__ptr__int__int__ptrref__int_(
        this: LvalueRef<Self>,
        init: LvalueRef<Option<unsafe fn(i32) -> i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        let init = (init.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::constructor_1_1(__p, Tag::new() , LvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) , ) ;
    }
    unsafe fn __set_1_int__ptr__int__noexcept_int__ptr__int__noexcept(
        this: LvalueRef<Self>,
        init: RvalueRef<Option<unsafe fn(i32) -> i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        let init = (init.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) , ) ;
    }
    unsafe fn __set_1_struct_Loud(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::constructor_1_1(__p, Tag::new() ) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) , ) ;
    }
    pub unsafe fn operator_assign_9_int__ptr__int__noexcept(
        this: LvalueRef<Self>,
        f: RvalueRef<Option<unsafe fn(i32) -> i32>>,
    ) -> LvalueRef<std_move_only_function_int__int__> {
        let this = (this.as_ptr() as *mut std_move_only_function_int__int__);
        let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        {
            temporary!(__tmp_1: std_move_only_function_int__int__ = ZeroInitialization::zero_init());
            std_move_only_function_int__int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_move_only_function_int__int__::constructor_4_2(
                            &raw mut __tmp_1,
                            RvalueRef::bind(f)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_move_only_function_int__const_Obj_ref__int__ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    ) {
        let f = (f.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::constructor_1_1(&raw mut (*this).__callable_) ;
        {
            if (*f).is_null() {
                return;
            }
        }
        std_move_only_function_int__const_Obj_ref__int__::__set_1_int__Obj_ptr__int__const_int__Obj_ptr__int__const ( LvalueRef::bind(this ) , RvalueRef ::bind ( f ) , ) ;
    }
}
static mut __accepts_54: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_int__const_Obj_ref__int__ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ , }
impl std_move_only_function_int__const_Obj_ref__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Self>,
        args_0: LvalueRef<Const<Obj>>,
        mut args_1: i32,
    ) -> i32 {
        let this = (this.as_ptr() as *mut std_move_only_function_int__const_Obj_ref__int__);
        let args_0 = (args_0.as_ptr() as *const Obj);
        return std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__call_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ) , LvalueRef ::bind ( args_0 ) , args_1 , ) ;
    }
    unsafe fn __set_1_int__Obj_ptr__int__const_int__Obj_ptr__int__const(
        this: LvalueRef<Self>,
        init: RvalueRef<
            MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>,
        >,
    ) {
        let this = (this.as_ptr() as *mut std_move_only_function_int__const_Obj_ref__int__);
        let init = (init.as_ptr()
            as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>);
        std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >::zero_init())); std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ) , ) ;
    }
}
impl std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_4_1(this: *mut Self, f: RvalueRef<FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > ); std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(&raw mut (*this).__callable_) ;
;
;
{ } std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::__set_1_class__lambda_at_move_only_function_cpp_54_50__class__lambda_at_move_only_function_cpp_54_50_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( f ) , ) ;
} }
static mut __accepts_58: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (!(false)) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn operator_call ( this: LvalueRef<Self> , args : ParameterObject<Vec<libc::c_char> > , ) { let args = (args.as_ptr() as *mut Vec<libc::c_char> ); let this = (this.as_ptr() as *mut std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());( { let __object = &raw mut ( * std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . __callable_ ) , ) ) ; temporary!(__tmp_2 = std::mem::replace((&mut ( * args ) ), vec![0]) ); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_virtual ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_2) , ) } ) } ;
return ;
;
} unsafe fn __set_1_class__lambda_at_move_only_function_cpp_54_50__class__lambda_at_move_only_function_cpp_54_50_ ( this: LvalueRef<Self> , init: RvalueRef<FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > >, ) { let this = (this.as_ptr() as *mut std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let init = (init.as_ptr() as *mut FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > ); std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::reset ( LvalueRef::bind(&raw mut ( * this ) . __callable_ ) , (base_ptr!({ let __p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, Tag::new() , RvalueRef::bind(init )) ;
__p } , __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) , ) ;
} }
pub static mut __cpp2rust_is_empty_callable_62: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_empty_callable_63: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_empty_callable_64: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_empty_callable_65: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_empty_callable_66: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_empty_callable_67: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_move_only_callable_int_ {
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_move_only_callable_int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_move_only_callable_int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_move_only_callable_int_),
    pub __call: unsafe fn(LvalueRef<std___cpp2rust_move_only_callable_int_>) -> i32,
}
impl std___cpp2rust_move_only_callable_int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int_>(
                c"St29__cpp2rust_move_only_callableIiJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this| pure_virtual_call(),
        };
    pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_))
            .__vptr
            .get()
            .__call;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_int_) {
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_);
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_move_only_callable_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_move_only_callable_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_move_only_callable_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_move_only_callable_int__int_),
    pub __call: unsafe fn(LvalueRef<std___cpp2rust_move_only_callable_int__int_>, i32) -> i32,
}
impl std___cpp2rust_move_only_callable_int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int__int_>(
                c"St29__cpp2rust_move_only_callableIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this, __a0| pure_virtual_call(),
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_))
            .__vptr
            .get()
            .__call;
        __f(this, __a0)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_int__int_) {
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_);
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_int__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_),
    pub __call: unsafe fn(
        LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
        LvalueRef<Const<Obj>>,
        i32,
    ) -> i32,
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable =
        std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>(
                c"St29__cpp2rust_move_only_callableIiJRK3ObjiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this, __a0, __a1| pure_virtual_call(),
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
        __a0: LvalueRef<Const<Obj>>,
        __a1: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_))
            .__vptr
            .get()
            .__call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_) {
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        let __p = (__p as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __vptr: VPtr<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable>, }
pub struct std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), pub __destroy: unsafe fn(*mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), pub __call: unsafe fn(LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, ParameterObject<Vec<libc::c_char> >) , }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St29__cpp2rust_move_only_callableIvJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),__call: |__this, __a0,| pure_virtual_call(),}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: ParameterObject<Vec<libc::c_char> >,) { let __f = (*(this.as_ptr() as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ )).__vptr.get().__call; __f(this, __a0,) } }
impl Polymorphic for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (__p as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) { let __p = (__p as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __p = (__p as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); } unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()> , init: RvalueRef<FnPtr<fn() -> i32 > >, ) { let init = (init.as_ptr() as *mut FnPtr<fn() -> i32 > ); std___cpp2rust_move_only_callable_int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * init ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_
{
    pub __base: std___cpp2rust_move_only_callable_int_,
    pub __f: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable = std___cpp2rust_move_only_callable_int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(c"St32__cpp2rust_move_only_callable_ofIZ4mainE3$_0RS0_iJEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, | unsafe { std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_ ), std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ )), ) },}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>, )  -> i32 { std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ), __base) as *mut std___cpp2rust_move_only_callable_int_ )), ) } }
impl Upcast<std___cpp2rust_move_only_callable_int_> for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { unsafe fn upcast(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ) -> *mut std___cpp2rust_move_only_callable_int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_ ) } }
impl Downcast<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_> for std___cpp2rust_move_only_callable_int_ { unsafe fn downcast(__p: *mut std___cpp2rust_move_only_callable_int_ ) -> *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_  { (derived_ptr!(__p, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { pub unsafe fn __call ( this: LvalueRef<Self> , ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); { return invoke_68 ( LvalueRef ::bind ( & mut ( * this ) . __f ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ ); std___cpp2rust_move_only_callable_int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * _a0 ) . __f .move_from() ); } }
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = (init.as_ptr() as *mut Quals);
        std___cpp2rust_move_only_callable_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*init));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    pub __base: std___cpp2rust_move_only_callable_int_,
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsRS0_iJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| unsafe {
                std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_),
                            std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                            __base
                        )
                            as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_),
                    ),
                )
            },
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_),
                __base
            ) as *mut std___cpp2rust_move_only_callable_int_),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
    ) -> *mut std___cpp2rust_move_only_callable_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_move_only_callable_int_,
    ) -> *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
            __base
        ) as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    pub unsafe fn __call(this: LvalueRef<Self>) -> i32 {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
        {
            return invoke_69(LvalueRef::bind(&mut (*this).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = (init.as_ptr() as *mut Quals);
        std___cpp2rust_move_only_callable_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*init));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    pub __base: std___cpp2rust_move_only_callable_int_,
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsRKS0_iJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| unsafe {
                std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_ ), std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ )), )
            },
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_),
                __base
            ) as *mut std___cpp2rust_move_only_callable_int_),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
    ) -> *mut std___cpp2rust_move_only_callable_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_move_only_callable_int_,
    ) -> *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
            __base
        ) as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) {
        let __p = (this.as_ptr()
            as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    pub unsafe fn __call(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
        {
            return invoke_70(LvalueRef::bind(&(*this).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = (init.as_ptr() as *mut Quals);
        std___cpp2rust_move_only_callable_int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*init));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    pub __base: std___cpp2rust_move_only_callable_int_,
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsOS0_iJEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| unsafe {
                std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int_),
                            std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                            __base
                        )
                            as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_),
                    ),
                )
            },
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr()
                    as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_),
                __base
            ) as *mut std___cpp2rust_move_only_callable_int_),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
    ) -> *mut std___cpp2rust_move_only_callable_int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_)
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_move_only_callable_int_,
    ) -> *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
            __base
        ) as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    pub unsafe fn __call(this: LvalueRef<Self>) -> i32 {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
        {
            return invoke_71(RvalueRef::bind(&mut (*this).__f));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_);
        std___cpp2rust_move_only_callable_int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write((*_a0).__f);
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()> , init: Option<unsafe fn(i32 ,) -> i32 > , ) { std___cpp2rust_move_only_callable_int__int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(init ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_
{
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    pub __f: Option<unsafe fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable = std___cpp2rust_move_only_callable_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(c"St32__cpp2rust_move_only_callable_ofIPDoFiiERKS1_iJiEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,| unsafe { std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_ ), std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ )), __a0,) },}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__int_::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ), __base) as *mut std___cpp2rust_move_only_callable_int__int_ )), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__int_> for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { unsafe fn upcast(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ) -> *mut std___cpp2rust_move_only_callable_int__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_> for std___cpp2rust_move_only_callable_int__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_move_only_callable_int__int_ ) -> *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_  { (derived_ptr!(__p, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { pub unsafe fn __call ( this: LvalueRef<Self> , mut args : i32 , ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); { return invoke_72 ( LvalueRef ::bind ( & ( ( * this ) . __f ) ) , RvalueRef ::bind ( & mut args ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); std___cpp2rust_move_only_callable_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( ( * _a0 ) . __f ) ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ ); std___cpp2rust_move_only_callable_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( ( * _a0 ) . __f ) ); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: Tag<()>,
        init: LvalueRef<Option<unsafe fn(i32) -> i32>>,
    ) {
        let init = (init.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
        std___cpp2rust_move_only_callable_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        (&raw mut (*this).__f).write((*init));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    pub __f: Option<unsafe fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
            >(c"St32__cpp2rust_move_only_callable_ofIPFiiERS1_iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>() { return __p.cast(); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_move_only_callable_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this, __a0| unsafe {
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_ ), std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ )), __a0,)
            },
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int__int_::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ ), __base) as *mut std___cpp2rust_move_only_callable_int__int_ )), __a0,)
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int__int_>
    for std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
    ) -> *mut std___cpp2rust_move_only_callable_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_)
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>
    for std___cpp2rust_move_only_callable_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_move_only_callable_int__int_,
    ) -> *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_
    {
        (derived_ptr!(__p, std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ )
    }
}
impl Polymorphic
    for std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    pub unsafe fn __call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
        {
            return invoke_73(
                LvalueRef::bind(&mut ((*this).__f)),
                RvalueRef::bind(&mut args),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        (&raw mut (*this).__f).write(((*_a0).__f));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ );
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        (&raw mut (*this).__f).write(((*_a0).__f));
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()> , init: RvalueRef<Option<unsafe fn(i32 ,) -> i32 > >, ) { let init = (init.as_ptr() as *mut Option<unsafe fn(i32 ,) -> i32 > ); std___cpp2rust_move_only_callable_int__int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * init ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_
{
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    pub __f: Option<unsafe fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable = std___cpp2rust_move_only_callable_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(c"St32__cpp2rust_move_only_callable_ofIPDoFiiERS1_iJiEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,| unsafe { std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_ ), std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ )), __a0,) },}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__int_::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ), __base) as *mut std___cpp2rust_move_only_callable_int__int_ )), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__int_> for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { unsafe fn upcast(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ) -> *mut std___cpp2rust_move_only_callable_int__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_> for std___cpp2rust_move_only_callable_int__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_move_only_callable_int__int_ ) -> *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_  { (derived_ptr!(__p, std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { pub unsafe fn __call ( this: LvalueRef<Self> , mut args : i32 , ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); { return invoke_74 ( LvalueRef ::bind ( & mut ( ( * this ) . __f ) ) , RvalueRef ::bind ( & mut args ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); std___cpp2rust_move_only_callable_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( ( * _a0 ) . __f ) ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ ); std___cpp2rust_move_only_callable_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( ( * _a0 ) . __f ) ); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()> , init: RvalueRef<MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Obj >>,i32 ,) -> i32 > > >, ) { let init = (init.as_ptr() as *mut MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Obj >>,i32 ,) -> i32 > > ); std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * init ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_
{
    pub __base: std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
    pub __f: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>,
}
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable = std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(c"St32__cpp2rust_move_only_callable_ofIM3ObjKFiiERS2_iJRKS0_iEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,__a1,| unsafe { std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ), std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ )), __a0,__a1,) },}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>, __a0: LvalueRef<Const<Obj >>,__a1: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ), __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ )), __a0,__a1,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_> for std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { unsafe fn upcast(__p: *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ) -> *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_> for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ) -> *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_  { (derived_ptr!(__p, std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base) as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { pub unsafe fn __call ( this: LvalueRef<Self> , args_0: LvalueRef<Const<Obj >>, mut args_1 : i32 , ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); let args_0 = (args_0.as_ptr() as *const Obj ); { return invoke_75 ( LvalueRef ::bind ( & mut ( * this ) . __f ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( & mut args_1 ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * _a0 ) . __f ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ ); std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); (&raw mut (*this).__f).write(( * _a0 ) . __f ); } }
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()>) {
        std___cpp2rust_move_only_callable_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).__f).write(<Loud>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    pub __f: Loud,
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                c"St32__cpp2rust_move_only_callable_ofI4LoudRS0_iJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    >()
                {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return (base_ptr!(__p, __base)
                        as *mut std___cpp2rust_move_only_callable_int__int_)
                        .cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = (derived_ptr!(
                    __this,
                    std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    __base
                )
                    as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this, __a0| unsafe {
                std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__call(
                    LvalueRef::bind(
                        (derived_ptr!(
                            (__this.as_ptr() as *mut std___cpp2rust_move_only_callable_int__int_),
                            std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                            __base
                        )
                            as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_),
                    ),
                    __a0,
                )
            },
        };
    pub unsafe fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int__int_::__call_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr()
                        as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_),
                    __base
                ) as *mut std___cpp2rust_move_only_callable_int__int_),
            ),
            __a0,
        )
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int__int_>
    for std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
    ) -> *mut std___cpp2rust_move_only_callable_int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_)
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>
    for std___cpp2rust_move_only_callable_int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_move_only_callable_int__int_,
    ) -> *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
            __base
        ) as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
    ) {
        let __p =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
        let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    pub unsafe fn __call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
        {
            return invoke_76(
                LvalueRef::bind(&mut (*this).__f),
                RvalueRef::bind(&mut args),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_);
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__VTABLE_0,
        ));
        Loud::constructor_2(&raw mut (*this).__f, RvalueRef::bind(&mut (*_a0).__f));
    }
}
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<()> , init: RvalueRef<FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > >, ) { let init = (init.as_ptr() as *mut FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > ); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).__f).write(( * init ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub __f : FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > , }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St32__cpp2rust_move_only_callable_ofIZ4mainE3$_0RS0_vJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,| unsafe { std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) },}; pub unsafe fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: ParameterObject<Vec<libc::c_char> >,) { std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Downcast<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn downcast(__p: *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn __call ( this: LvalueRef<Self> , args : ParameterObject<Vec<libc::c_char> > , ) { let args = (args.as_ptr() as *mut Vec<libc::c_char> ); let this = (this.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); { invoke_77 ( LvalueRef ::bind ( & mut ( * this ) . __f ) , RvalueRef ::bind ( args ) , ) ;
} } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).__f).write(( * _a0 ) . __f .copy_from() ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ ); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); (&raw mut (*this).__f).write(( * _a0 ) . __f .move_from() ); } }
pub type Color = u8;
pub const Color_Red: Color = 3;
pub type Plain = i32;
pub const Plain_P: Plain = -2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Quals {
    __empty: u8,
}
impl Quals {
    pub unsafe fn operator_call_1(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Quals);
        return 1;
    }
    pub unsafe fn operator_call_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Quals);
        return 2;
    }
    pub unsafe fn operator_call_3(this: RvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Quals);
        return 3;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Loud {
    __empty: u8,
}
impl Loud {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<Loud>) {
        let _a0 = (_a0.as_ptr() as *mut Loud);
        (&raw mut (*this).__empty).write(0);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const Loud);
        return x;
    }
}
impl Destructible for Loud {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Loud);
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"~".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
}
impl Default for Loud {
    fn default() -> Self {
        unsafe { Loud { __empty: 0 } }
    }
}
pub unsafe fn twice_78(mut x: i32) -> i32 {
    return ((2) * (x));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Obj {
    pub v: i32,
}
impl Obj {
    pub unsafe fn get(this: LvalueRef<Const<Self>>, mut d: i32) -> i32 {
        let this = (this.as_ptr() as *const Obj);
        return (((*this).v) + (d));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(f, (std_move_only_function_int____), |f| {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: FnPtr<fn() -> i32 > = ZeroInitialization::zero_init());
        std_move_only_function_int____::constructor_4_1(
            f,
            RvalueRef::bind(temporary!(
                __tmp_3 = lambda!(
                    {
                        #[move_constructor(std_unique_ptr_int__std_default_delete_int__::constructor_6)] let p : std_unique_ptr_int__std_default_delete_int__ = { let mut __v: std_unique_ptr_int__std_default_delete_int__  = ZeroInitialization::zero_init(); ( { temporary!(__tmp_4 = 8 ); make_unique_13 ( &raw mut __v , RvalueRef ::bind ( & mut __tmp_4 ) , ) } ) ;
__v } ;
                    },
                    || -> i32 {
                        return ( * ( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const p ) , ) ).as_ptr() as *mut i32 ) ) .prefix_inc() ) ;
                    }
                )
            )),
        )
    });
    {
        match (({
            let mut __tmp_6 =
                { std_move_only_function_int____::operator_call(LvalueRef::bind(&raw mut f)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_6));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(
                    (std_move_only_function_int____::operator_call(LvalueRef::bind(&raw mut f))),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(
        g,
        std_move_only_function_int____::constructor_3(RvalueRef::bind(&mut f))
    );
    {
        match ((match ((match (({
            let mut __tmp_10 =
                { std_move_only_function_int____::to_bool(LvalueRef::bind(&raw const f)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_10));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_9,) => {
                (*__tmp_9)
                    .put((std_move_only_function_int____::to_bool(LvalueRef::bind(&raw const g))));
                &raw mut (*__tmp_9)
            }
        } as *mut Stream),)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(
                    ({
                        let _f: *const std_move_only_function_int____ = &f;
                        operator_eq_14(LvalueRef::bind(_f), std::ptr::null_mut())
                    }),
                );
                &raw mut (*__tmp_8)
            }
        } as *mut Stream),)
        {
            (__tmp_7,) => {
                (*__tmp_7).put(
                    (!({
                        let _f: *const std_move_only_function_int____ = &g;
                        operator_eq_14(LvalueRef::bind(_f), std::ptr::null_mut())
                    })),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_15: Quals = ZeroInitialization::zero_init());
        temporary!(__tmp_14: std_move_only_function_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: Quals = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_move_only_function_int____const_ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: Quals = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_move_only_function_int____refref_ = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_13 = {
                    std_move_only_function_int____::operator_call(LvalueRef::bind(
                        &mut (*(temporary!(
                            __tmp_14,
                            std_move_only_function_int____::constructor_4_2(
                                &raw mut __tmp_14,
                                RvalueRef::bind(temporary!(__tmp_15 = <Quals>::default()))
                            )
                        ))),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_13));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put(
                        (std_move_only_function_int____const_::operator_call(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_16,
                                std_move_only_function_int____const_::constructor_4_1(
                                    &raw mut __tmp_16,
                                    RvalueRef::bind(temporary!(__tmp_17 = <Quals>::default()))
                                )
                            ))),
                        ))),
                    );
                    &raw mut (*__tmp_12)
                }
            } as *mut Stream),)
            {
                (__tmp_11,) => {
                    (*__tmp_11).put(
                        (std_move_only_function_int____refref_::operator_call(RvalueRef::bind(
                            &mut (*(temporary!(
                                __tmp_18,
                                std_move_only_function_int____refref_::constructor_4_1(
                                    &raw mut __tmp_18,
                                    RvalueRef::bind(temporary!(__tmp_19 = <Quals>::default()))
                                )
                            ))),
                        ))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(
        h,
        std_move_only_function_int__int__const_noexcept_::constructor_4_1(Some(
            twice_78 as unsafe fn(i32) -> i32
        ))
    );
    {
        {
            let mut __tmp_20 = {
                std_move_only_function_int__int__const_noexcept_::operator_call(
                    LvalueRef::bind(&raw const h),
                    4,
                )
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_20));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut none: Option<unsafe fn(i32) -> i32> = None;
    object!(
        n,
        std_move_only_function_int__int__::constructor_4_1(LvalueRef::bind(&mut none))
    );
    {
        {
            let mut __tmp_21 =
                { !(std_move_only_function_int__int__::to_bool(LvalueRef::bind(&raw const n))) };
            (*libcc2rs::cout_unsafe()).put((__tmp_21));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_22: Option<unsafe fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_22 = (Some(twice_78 as unsafe fn(i32) -> i32)));
            std_move_only_function_int__int__::operator_assign_9_int__ptr__int__noexcept(
                LvalueRef::bind(&raw mut n),
                RvalueRef::bind(&mut __tmp_22),
            )
        })
    };
    {
        {
            let mut __tmp_23 = {
                std_move_only_function_int__int__::operator_call(LvalueRef::bind(&raw mut n), 5)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_23));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(m, (std_move_only_function_int__const_Obj_ref__int__), |m| {
        temporary!(__tmp_24: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<Obj >>,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        std_move_only_function_int__const_Obj_ref__int__::constructor_4_1(
            m,
            RvalueRef::bind(temporary!(
                __tmp_24 = MemberFunctionPointer::new(Some(
                    Obj::get as unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32
                ))
            )),
        )
    });
    {
        temporary!(__tmp_26: Obj = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_25 = {
                    ({
                        temporary!(__tmp_26 = Obj { v: 4 });
                        std_move_only_function_int__const_Obj_ref__int__::operator_call(
                            LvalueRef::bind(&raw mut m),
                            LvalueRef::bind(&mut __tmp_26),
                            3,
                        )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_25));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        object!(
            l,
            std_move_only_function_int__int__::constructor_5_3(Tag::new())
        );
        {
            let mut __tmp_27 = {
                std_move_only_function_int__int__::operator_call(LvalueRef::bind(&raw mut l), 2)
            };
            (*libcc2rs::cout_unsafe()).put((__tmp_27));
        };
        std_move_only_function_int__int__::operator_assign_8(
            LvalueRef::bind(&raw mut l),
            std::ptr::null_mut(),
        );
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        };
    }
    object!(v, (std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |v| { temporary!(__tmp_28: FnPtr<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 > = ZeroInitialization::zero_init());std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_4_1(v, RvalueRef::bind(temporary!(__tmp_28 = FnPtr::<fn(ParameterObject<Vec<libc::c_char> >,) -> i32 >::new ( | s : ParameterObject<Vec<libc::c_char> > , | -> i32 { unsafe { let s = (s.as_ptr() as *mut Vec<libc::c_char> ); { {((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&( * s ) )));} ;
 {((*libcc2rs::cout_unsafe()) ).put((( '\n' as libc::c_char ) ));} } ;
return 1 ;
} } ) ) ))  });
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_29 = std::slice::from_raw_parts(
                    (c"text".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(&raw mut v ) , ParameterObject::bind(& mut __tmp_29) , )
        })
    };
    {
        match (({
            let mut __tmp_31 = { ((Color_Red as u8) as i32) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_31));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_30,) => {
                (*__tmp_30).put((Plain_P as i32));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn invoke_68(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    return __invoke_1(LvalueRef::bind(f));
}
pub unsafe fn invoke_69(f: LvalueRef<Quals>) -> i32 {
    let f = (f.as_ptr() as *mut Quals);
    return __invoke_2(LvalueRef::bind(f));
}
pub unsafe fn invoke_70(f: LvalueRef<Const<Quals>>) -> i32 {
    let f = (f.as_ptr() as *const Quals);
    return __invoke_3(LvalueRef::bind(f));
}
pub unsafe fn invoke_71(f: RvalueRef<Quals>) -> i32 {
    let f = (f.as_ptr() as *mut Quals);
    return __invoke_4(RvalueRef::bind(f));
}
pub unsafe fn invoke_72(
    f: LvalueRef<Const<Option<unsafe fn(i32) -> i32>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *const Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_5(LvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_73(f: LvalueRef<Option<unsafe fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_6(LvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_74(f: LvalueRef<Option<unsafe fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_7(LvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_75(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    args_1: LvalueRef<Const<Obj>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Obj>>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *const Obj);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_8(
        LvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_76(f: LvalueRef<Loud>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Loud);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_9(LvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_77(
    f: LvalueRef<FnPtr<fn(ParameterObject<Vec<libc::c_char>>) -> i32>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(ParameterObject<Vec<libc::c_char>>) -> i32>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    return __invoke_10(LvalueRef::bind(f), RvalueRef::bind(args));
}
impl MoveAssignable for std_move_only_function_int____ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int____const_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____const_::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int____refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____refref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int__const_Obj_ref__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_move_only_function_int__const_Obj_ref__int__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_move_only_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int__int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int__int__const_noexcept_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_move_only_function_int__int__const_noexcept_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __accepts_15);
    libcc2rs::LazyStatic::get(&raw mut __accepts_19);
    libcc2rs::LazyStatic::get(&raw mut __accepts_23);
    libcc2rs::LazyStatic::get(&raw mut __accepts_27);
    libcc2rs::LazyStatic::get(&raw mut __accepts_31);
    libcc2rs::LazyStatic::get(&raw mut __accepts_34);
    libcc2rs::LazyStatic::get(&raw mut __accepts_38);
    libcc2rs::LazyStatic::get(&raw mut __accepts_42);
    libcc2rs::LazyStatic::get(&raw mut __accepts_46);
    libcc2rs::LazyStatic::get(&raw mut __accepts_50);
    libcc2rs::LazyStatic::get(&raw mut __accepts_54);
    libcc2rs::LazyStatic::get(&raw mut __accepts_58);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_62);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_63);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_64);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_65);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_66);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_empty_callable_67);
}
