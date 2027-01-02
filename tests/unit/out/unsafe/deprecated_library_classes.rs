#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_deref_0(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>>,
    object: LvalueRef<*mut X>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>;
    let object = object.as_ptr() as *mut *mut X;
    return (*f).call(LvalueRef::bind(&(*(*object))));
}
pub unsafe fn __invoke_1(
    f: LvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>>,
    args: LvalueRef<*mut X>,
) -> i32 {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>;
    let args = args.as_ptr() as *mut *mut X;
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_0(LvalueRef::bind(f), LvalueRef::bind(args));
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(
    f: LvalueRef<Option<unsafe fn(i32, i64) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i64>,
) -> i32 {
    let f = f.as_ptr() as *mut Option<unsafe fn(i32, i64) -> i32>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i64;
    {
        return (*f).unwrap()(*args_1, *args_2);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__X_ptr_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut X>,
    ) {
        let first = first.as_ptr() as *mut *mut X;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__X_ptr_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: *mut X,
}
impl std___cpp2rust_tuple_elements_0__X_ptr_ {}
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
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_ptr() as *const std___cpp2rust_placeholder_1_;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__X_ptr_>,
) -> LvalueRef<*mut X> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__X_ptr_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__;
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
impl std_tuple_X_ptr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<*mut X>) {
        let values = values.as_ptr() as *mut *mut X;
        std___cpp2rust_tuple_elements_0__X_ptr_::constructor_2_1(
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
pub struct std_tuple_X_ptr__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_X_ptr_ {
    pub __elements: std___cpp2rust_tuple_elements_0__X_ptr_,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *const std___cpp2rust_placeholder_1_;
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_X_ptr_>) -> LvalueRef<*mut X> {
    let t = t.as_ptr() as *mut std_tuple_X_ptr_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut *mut X,
    );
}
pub unsafe fn get_7(t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_8(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__;
    return LvalueRef::bind(
        (__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: EmptyObject,
}
pub static mut _1_9: std::cell::LazyCell<std___cpp2rust_placeholder_1_> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>>,
        bound: RvalueRef<*mut X>,
    ) {
        let f =
            f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>;
        let bound = bound.as_ptr() as *mut *mut X;
        (&raw mut (*this).f_).write(*f);
        std_tuple_X_ptr_::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound));
    }
}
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    pub __base:
        EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__int__X_ptr____const__void_>,
    f_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>,
    bound_: std_tuple_X_ptr_,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    pub unsafe fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_;
        return std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__X_ptr__void__const__struct_X_ptr__0 ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0_ >::default() , ) ;
    }
    unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__X_ptr__void__const__struct_X_ptr__0(
        self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) -> i32 {
        let self_ = self_.as_ptr()
            as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_;
        let bound: *mut std_tuple_X_ptr_ = &mut (*self_).bound_;
        {
            return __invoke_1(
                LvalueRef::bind(&mut (*self_).f_),
                LvalueRef::bind(
                    (std___cpp2rust_bound_X_ptr__void_::get_1_struct_X_ptr(LvalueRef::bind(
                        (get_6(LvalueRef::bind(bound))).as_ptr() as *mut *mut X,
                    )))
                    .as_ptr() as *mut *mut X,
                ),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(i32 ,i64 ,) -> i32 > , bound_2: RvalueRef<i32 >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 =  bound_2.as_ptr() as *mut i32  ; let bound_3 =  bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_  ; (&raw mut (*this).f_).write(f ); std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 )) ;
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
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__
{
    pub __base:
        EmptyBase<std___cpp2rust_bind_result_std___cpp2rust_deduced__int__ptr__int__long___void_>,
    f_: Option<unsafe fn(i32, i64) -> i32>,
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_long ( this: LvalueRef<Self> , args: RvalueRef<i64 >, ) -> i32 { let this =  this.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i64  ; return std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__ptr__int__long___int__struct_std___cpp2rust_placeholder_1____0_1_long ( LvalueRef ::bind ( & mut ( * this ) ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__int__ptr__int__long___int__struct_std___cpp2rust_placeholder_1____0_1_long ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i64 >, ) -> i32 { let self_ =  self_.as_ptr() as *mut std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__  ; let args =  args.as_ptr() as *mut i64  ; let bound : *mut std_tuple_int__std___cpp2rust_placeholder_1__ = & mut ( * self_ ) . bound_ ;
;
;
{ return   { let _args_1: *mut i32  =  (std___cpp2rust_bound_int__void_::get_1_int_long ( LvalueRef ::bind (  (get_7 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut i32   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32   ; let _args_2: *mut i64  =  (std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__long ( LvalueRef ::bind (  (get_8 ( LvalueRef ::bind ( bound ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_   ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i64   ; __invoke_2 ( LvalueRef ::bind ( & mut ( ( * self_ ) . f_ ) ) , LvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn __cpp2rust_nth_argument_10(arg: RvalueRef<i64>) -> RvalueRef<i64> {
    let arg = arg.as_ptr() as *mut i64;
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
pub struct std___cpp2rust_bound_X_ptr__result_X_ptr_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrconst_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrvolatile_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_X_ptr__result_X_ptrconst_volatile_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_X_ptr__void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_X_ptr__void_ {
    pub unsafe fn get_1_struct_X_ptr(bound: LvalueRef<*mut X>) -> LvalueRef<*mut X> {
        let bound = bound.as_ptr() as *mut *mut X;
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int__long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_int__long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_volatile_int__long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_const_volatile_int__long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bound_int__void_ {
    pub unsafe fn get_1_int_long(bound: LvalueRef<i32>, _a1: RvalueRef<i64>) -> LvalueRef<i32> {
        let bound = bound.as_ptr() as *mut i32;
        let _a1 = _a1.as_ptr() as *mut i64;
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___long_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___long_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___long_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___long_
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
    pub unsafe fn get_1_struct_std___cpp2rust_placeholder_1__long(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i64>,
    ) -> RvalueRef<i64> {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_placeholder_1_;
        let args = args.as_ptr() as *mut i64;
        return RvalueRef::bind(
            (__cpp2rust_nth_argument_10(RvalueRef::bind(args))).as_ptr() as *mut i64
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
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__int__X_ptr____const__void_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__int__ptr__int__long___void_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {}
impl std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ { }
pub unsafe fn bind_11(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>>,
    args: RvalueRef<*mut X>,
) -> std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ {
    let f = f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<X>>) -> i32>>;
    let args = args.as_ptr() as *mut *mut X;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(args),
        );
        __v
    };
}pub unsafe fn bind_12 ( f : Option<unsafe fn(i32 ,i64 ,) -> i32 > , args_1: RvalueRef<i32 >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__{
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *const std___cpp2rust_placeholder_1_;
    return {
        let mut __v: std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_auto_ptr_Derived_ {
    pointer_: *mut Derived,
}
impl std_auto_ptr_Derived_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Derived) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut other: std_auto_ptr_ref_Derived_) {
        (&raw mut (*this).pointer_).write(other.pointer);
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Derived {
        let this = this.as_ptr() as *mut std_auto_ptr_Derived_;
        let mut p: *mut Derived = (*this).pointer_;
        (*this).pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn to_std_auto_ptr_ref_Derived__14_struct_Derived(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_Derived_ {
        let this = this.as_ptr() as *mut std_auto_ptr_Derived_;
        return {
            let mut __v: std_auto_ptr_ref_Derived_ = ZeroInitialization::zero_init();
            std_auto_ptr_ref_Derived_::constructor_1(
                &raw mut __v,
                std_auto_ptr_Derived_::release(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn to_std_auto_ptr_ref_Base__14_struct_Base(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_Base_ {
        let this = this.as_ptr() as *mut std_auto_ptr_Derived_;
        return {
            let mut __v: std_auto_ptr_ref_Base_ = ZeroInitialization::zero_init();
            std_auto_ptr_ref_Base_::constructor_1(
                &raw mut __v,
                base_ptr!(
                    std_auto_ptr_Derived_::release(LvalueRef::bind(this),),
                    __base
                ) as *mut Base,
            );
            __v
        };
    }
}
impl Destructible for std_auto_ptr_Derived_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_auto_ptr_Derived_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_auto_ptr_VDerived_ {
    pointer_: *mut VDerived,
}
impl std_auto_ptr_VDerived_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut VDerived) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut other: std_auto_ptr_ref_VDerived_) {
        (&raw mut (*this).pointer_).write(other.pointer);
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut VDerived {
        let this = this.as_ptr() as *mut std_auto_ptr_VDerived_;
        let mut p: *mut VDerived = (*this).pointer_;
        (*this).pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn to_std_auto_ptr_ref_VDerived__14_struct_VDerived(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_VDerived_ {
        let this = this.as_ptr() as *mut std_auto_ptr_VDerived_;
        return {
            let mut __v: std_auto_ptr_ref_VDerived_ = ZeroInitialization::zero_init();
            std_auto_ptr_ref_VDerived_::constructor_1(
                &raw mut __v,
                std_auto_ptr_VDerived_::release(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn to_std_auto_ptr_ref_VBase__14_struct_VBase(
        this: LvalueRef<Self>,
    ) -> std_auto_ptr_ref_VBase_ {
        let this = this.as_ptr() as *mut std_auto_ptr_VDerived_;
        return {
            let mut __v: std_auto_ptr_ref_VBase_ = ZeroInitialization::zero_init();
            std_auto_ptr_ref_VBase_::constructor_1(
                &raw mut __v,
                base_ptr!(
                    std_auto_ptr_VDerived_::release(LvalueRef::bind(this),),
                    __base
                ) as *mut VBase,
            );
            __v
        };
    }
}
impl Destructible for std_auto_ptr_VDerived_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_auto_ptr_VDerived_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut VBase;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_auto_ptr_Base_ {
    pointer_: *mut Base,
}
impl std_auto_ptr_Base_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Base) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn operator_assign_8(
        this: LvalueRef<Self>,
        mut other: std_auto_ptr_ref_Base_,
    ) -> LvalueRef<std_auto_ptr_Base_> {
        let this = this.as_ptr() as *mut std_auto_ptr_Base_;
        std_auto_ptr_Base_::reset(LvalueRef::bind(this), other.pointer);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Base {
        let this = this.as_ptr() as *const std_auto_ptr_Base_;
        return (*this).pointer_;
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut Base) {
        let this = this.as_ptr() as *mut std_auto_ptr_Base_;
        if (p) != ((*this).pointer_) {
            {
                let __p = (*this).pointer_;
                if !__p.is_null() {
                    let __p = __p as *mut Base;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).pointer_ = p;
        }
    }
}
impl Destructible for std_auto_ptr_Base_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_auto_ptr_Base_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = __p as *mut Base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_auto_ptr_VBase_ {
    pointer_: *mut VBase,
}
impl std_auto_ptr_VBase_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut VBase) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut other: std_auto_ptr_ref_VBase_) {
        (&raw mut (*this).pointer_).write(other.pointer);
    }
    pub unsafe fn operator_assign_8(
        this: LvalueRef<Self>,
        mut other: std_auto_ptr_ref_VBase_,
    ) -> LvalueRef<std_auto_ptr_VBase_> {
        let this = this.as_ptr() as *mut std_auto_ptr_VBase_;
        std_auto_ptr_VBase_::reset(LvalueRef::bind(this), other.pointer);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reset(this: LvalueRef<Self>, mut p: *mut VBase) {
        let this = this.as_ptr() as *mut std_auto_ptr_VBase_;
        if (p) != ((*this).pointer_) {
            {
                let __p = (*this).pointer_;
                if !__p.is_null() {
                    let __p = __p as *mut VBase;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).pointer_ = p;
        }
    }
}
impl Destructible for std_auto_ptr_VBase_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_auto_ptr_VBase_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = __p as *mut VBase;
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
pub struct std_auto_ptr_ref_Derived_ {
    pub pointer: *mut Derived,
}
impl std_auto_ptr_ref_Derived_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Derived) {
        (&raw mut (*this).pointer).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_auto_ptr_ref_VDerived_ {
    pub pointer: *mut VDerived,
}
impl std_auto_ptr_ref_VDerived_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut VDerived) {
        (&raw mut (*this).pointer).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_auto_ptr_ref_Base_ {
    pub pointer: *mut Base,
}
impl std_auto_ptr_ref_Base_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Base) {
        (&raw mut (*this).pointer).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_auto_ptr_ref_VBase_ {
    pub pointer: *mut VBase,
}
impl std_auto_ptr_ref_VBase_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut VBase) {
        (&raw mut (*this).pointer).write(p);
    }
}
pub type std_pointer_safety = i32;
pub const std_pointer_safety_relaxed: std_pointer_safety = 0;
pub const std_pointer_safety_preferred: std_pointer_safety = 1;
pub const std_pointer_safety_strict: std_pointer_safety = 2;
pub unsafe fn get_pointer_safety_13() -> std_pointer_safety {
    return std_pointer_safety_relaxed;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub b: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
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
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_ptr() as *mut Base;
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.as_ptr() as *const Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).b).write(1);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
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
pub struct Derived {
    pub __base: Base,
    pub d: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Derived, __base) as *mut Derived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Derived {
    unsafe fn delete_virtual(__p: *mut Derived) {
        let __p = base_ptr!(__p, __base) as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Derived {
    unsafe fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_ptr() as *mut Derived;
        let __p = base_ptr!(__p, __base) as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.as_ptr() as *const Derived;
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_ptr() as *mut Derived;
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Derived::__VTABLE_0));
        (&raw mut (*this).d).write(2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct VBase {
    pub __vptr: VPtr<VBase_VTable>,
}
pub struct VBase_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut VBase, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut VBase),
    pub __destroy: unsafe fn(*mut VBase),
}
impl VBase {
    const __VTABLE_0: VBase_VTable = VBase_VTable {
        __type: TypeInfo::of::<VBase>(c"5VBase"),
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
impl VBase {
    unsafe fn delete_virtual(__p: *mut VBase) {
        let __p = __p as *mut VBase;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VBase {
    unsafe fn destroy_virtual(this: LvalueRef<VBase>) {
        let __p = this.as_ptr() as *mut VBase;
        let __p = __p as *mut VBase;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VBase {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<VBase>>) {
        let _a0 = _a0.as_ptr() as *const VBase;
        (&raw mut (*this).__vptr).write(VPtr::new(&VBase::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&VBase::__VTABLE_0));
    }
}
impl Destructible for VBase {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut VBase;
        (&raw mut (*this).__vptr).write(VPtr::new(&VBase::__VTABLE_0));
        libc::puts(c"~VBase".as_ptr());
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct VDerived {
    pub __base: VBase,
}
impl VDerived {
    const __VTABLE_0: VBase_VTable = VBase_VTable {
        __type: TypeInfo::of::<VDerived>(c"8VDerived"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, VDerived, __base) as *mut VDerived;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VDerived>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, VDerived, __base) as *mut VDerived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, VDerived, __base) as *mut VDerived;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl VDerived {
    unsafe fn delete_virtual(__p: *mut VDerived) {
        let __p = base_ptr!(__p, __base) as *mut VBase;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VDerived {
    unsafe fn destroy_virtual(this: LvalueRef<VDerived>) {
        let __p = this.as_ptr() as *mut VDerived;
        let __p = base_ptr!(__p, __base) as *mut VBase;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VDerived {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<VDerived>>) {
        let _a0 = _a0.as_ptr() as *const VDerived;
        VBase::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VDerived::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        VBase::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VDerived::__VTABLE_0));
    }
}
impl Destructible for VDerived {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut VDerived;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VDerived::__VTABLE_0));
        libc::puts(c"~VDerived".as_ptr());
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn make_14(__return: *mut std_auto_ptr_Derived_) {
    {
        temporary!(__tmp_0: std_auto_ptr_Derived_ = ZeroInitialization::zero_init());
        std_auto_ptr_Derived_::constructor_4(
            __return,
            std_auto_ptr_Derived_::to_std_auto_ptr_ref_Derived__14_struct_Derived(LvalueRef::bind(
                &mut (*(temporary!(
                    __tmp_0,
                    std_auto_ptr_Derived_::constructor_1(&raw mut __tmp_0, {
                        let __p: *mut Derived = Box::leak(Box::new(<Derived>::zero_init()));
                        Derived::constructor_1(__p);
                        __p
                    })
                ))),
            )),
        )
    };
    return;
}
pub unsafe fn vmake_15(__return: *mut std_auto_ptr_VDerived_) {
    {
        temporary!(__tmp_1: std_auto_ptr_VDerived_ = ZeroInitialization::zero_init());
        std_auto_ptr_VDerived_::constructor_4(
            __return,
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VDerived__14_struct_VDerived(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_1,
                        std_auto_ptr_VDerived_::constructor_1(&raw mut __tmp_1, {
                            let __p: *mut VDerived = Box::leak(Box::new(<VDerived>::zero_init()));
                            VDerived::constructor_1(__p);
                            __p
                        })
                    ))),
                ),
            ),
        )
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X {
    __empty: EmptyObject,
}
impl X {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const X;
        return 3;
    }
    pub unsafe fn g(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = this.as_ptr() as *mut X;
        return i;
    }
}
pub unsafe fn fn_16(mut a: i32, mut b: i64) -> i32 {
    return (a) + (b as i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, std_auto_ptr_Base_::constructor_1(std::ptr::null_mut()));
    {
        temporary!(__tmp_2: std_auto_ptr_Derived_ = ZeroInitialization::zero_init());
        std_auto_ptr_Base_::operator_assign_8(
            LvalueRef::bind(&raw mut p),
            std_auto_ptr_Derived_::to_std_auto_ptr_ref_Base__14_struct_Base(LvalueRef::bind(
                &mut (*(temporary!(__tmp_2, make_14(&raw mut __tmp_2,)))),
            )),
        )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_auto_ptr_Base_::operator_arrow(LvalueRef::bind(&raw const p))).b,
    );
    object!(q, std_auto_ptr_VBase_::constructor_1(std::ptr::null_mut()));
    {
        temporary!(__tmp_3: std_auto_ptr_VDerived_ = ZeroInitialization::zero_init());
        std_auto_ptr_VBase_::operator_assign_8(
            LvalueRef::bind(&raw mut q),
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VBase__14_struct_VBase(LvalueRef::bind(
                &mut (*(temporary!(__tmp_3, vmake_15(&raw mut __tmp_3,)))),
            )),
        )
    };
    object!(r, std_auto_ptr_VBase_, |r| {
        temporary!(__tmp_4: std_auto_ptr_VDerived_ = ZeroInitialization::zero_init());
        std_auto_ptr_VBase_::constructor_4(
            r,
            std_auto_ptr_VDerived_::to_std_auto_ptr_ref_VBase__14_struct_VBase(LvalueRef::bind(
                &mut (*(temporary!(__tmp_4, vmake_15(&raw mut __tmp_4,)))),
            )),
        )
    });
    libc::puts(c"made".as_ptr());
    let mut x: X = <X>::default();
    let mut b: std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_ = {
        temporary!(__tmp_5: MemberFunctionPointer< Option<unsafe fn(LvalueRef<Const<X >>,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut X = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_5 =
                    MemberFunctionPointer::new(Some(X::f as unsafe fn(LvalueRef<Const<X>>) -> i32))
            );
            temporary!(__tmp_6 = &mut x as *mut X);
            bind_11(RvalueRef::bind(&mut __tmp_5), RvalueRef::bind(&mut __tmp_6))
        }
    };
    let mut v: i32 =
        std___cpp2rust_bind_std___cpp2rust_deduced__int__X_ptr____const__X_ptr_::operator_call_2(
            LvalueRef::bind(&raw mut b),
        );
    let mut c : std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());  { temporary!(__tmp_7 = 1 ); bind_12 ( Some(fn_16 as unsafe fn(i32 ,i64 ,) -> i32 ) , RvalueRef ::bind ( & mut __tmp_7 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_9)) ) , ) }   } ;
    let mut w: i32 = {
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = 4_i64);
            std___cpp2rust_bind_std___cpp2rust_deduced__int__ptr__int__long___int__std___cpp2rust_placeholder_1__ :: operator_call_2_long ( LvalueRef::bind(&raw mut c ) , RvalueRef ::bind ( & mut __tmp_8 ) , )
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, v, w);
    let mut s: std_pointer_safety = get_pointer_safety_13();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((s) == (std_pointer_safety_relaxed)) as i32,
    );
    0
}
impl CopyAssignable for std_tuple_X_ptr_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_X_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_X_ptr_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_X_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _1_9);
}
