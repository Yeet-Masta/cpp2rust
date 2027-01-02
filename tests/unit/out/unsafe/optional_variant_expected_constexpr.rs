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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub unsafe fn __cpp2rust_construct_3(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    construct_at_4(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_5(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    construct_at_6(object, RvalueRef::bind(args));
}
pub unsafe fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<libc::c_char>>) -> u64 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = (*args).clone());
                (*f).spec::<fn(ParameterObject<Vec<libc::c_char>>) -> usize>(0)
                    .call(ParameterObject::bind(&mut __tmp_0))
            }
        } as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: RvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> std_optional_unsigned_long_ {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return (*f)
            .spec::<fn(LvalueRef<Vec<libc::c_char>>) -> std_optional_unsigned_long_>(0)
            .call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: RvalueRef<u64>) -> u64 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut u64;
    {
        return (*f).spec::<fn(u64) -> u64>(0).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
impl std_unexpected_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: RvalueRef<i32>) {
        let error = error.as_ptr() as *mut i32;
        (&raw mut (*this).error_).write(*error);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_unexpected_int_ {
    error_: i32,
}
impl std_unexpected_int_ {
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<i32> {
        let this = this.as_ptr() as *mut std_unexpected_int_;
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: *const [libc::c_char; 2]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_2(this: *mut Self, error: *const [libc::c_char; 3]) {
        (&raw mut (*this).error_).write((*error).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_unexpected_const_char_ptr_ {
    error_: *const libc::c_char,
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn error_11(this: RvalueRef<Self>) -> RvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *mut std_unexpected_const_char_ptr_;
        return RvalueRef::bind(&mut (*this).error_);
    }
}
impl std_expected_int__int_ {
    pub unsafe fn constructor_7_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_int__int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_expected_int__int_ {
    pub unsafe fn constructor_9_2(this: *mut Self, other: RvalueRef<std_unexpected_int_>) {
        let other = other.as_ptr() as *mut std_unexpected_int_;
        std_cpp2rust_expected_storage_int__int__true_::constructor_4_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_10),
            RvalueRef::bind(
                (std_unexpected_int_::error_11(RvalueRef::bind(&raw mut (*other)))).as_ptr()
                    as *mut i32,
            ),
        );
    }
}
static mut trivial__12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copies__14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_int__int_ {
    pub __base: std_cpp2rust_expected_storage_int__int__true_,
}
impl std_expected_int__int_ {
    pub unsafe fn operator_deref_27(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_expected_int__int_;
        return LvalueRef::bind(&(*this).__base.anon_11.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_expected_int__int_;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn value_33(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_expected_int__int_;
        if !(std_expected_int__int_::has_value(LvalueRef::bind(this))) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_expected_access_int_ =
                        Box::leak(Box::new(<std_bad_expected_access_int_>::zero_init()));
                    std_bad_expected_access_int_::constructor_1(__p, (*this).__base.anon_11.error_);
                    __p
                },
                "bad_expected_access<int>",
                [
                    ("St19bad_expected_accessIiE", |__p| Box::new(__p)),
                    ("St19bad_expected_accessIvE", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_bad_expected_access_void_)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return LvalueRef::bind(&(*this).__base.anon_11.value_);
    }
    pub unsafe fn error_37(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_expected_int__int_;
        return LvalueRef::bind(&(*this).__base.anon_11.error_);
    }
    pub unsafe fn error_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_expected_int__int_;
        return LvalueRef::bind(&mut (*this).__base.anon_11.error_);
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_expected_int__int_;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
        } else {
        }
    }
    pub unsafe fn operator_assign_21_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_int_>,
    ) -> LvalueRef<std_expected_int__int_> {
        let this = this.as_ptr() as *mut std_expected_int__int_;
        let other = other.as_ptr() as *mut std_unexpected_int_;
        std_expected_int__int_::assign_error_65_int(
            LvalueRef::bind(this),
            RvalueRef::bind(
                (std_unexpected_int_::error_11(RvalueRef::bind(&raw mut (*other)))).as_ptr()
                    as *mut i32,
            ),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn construct_error_62_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_expected_int__int_;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_3(
            LvalueRef::bind(&mut (*this).__base.anon_11.error_),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_error_65_int(this: LvalueRef<Self>, error: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_expected_int__int_;
        let error = error.as_ptr() as *mut i32;
        if !(std_expected_int__int_::has_value(LvalueRef::bind((this).cast_const()))) {
            (*this).__base.anon_11.error_ = *error;
        } else {
            std_expected_int__int_::clear(LvalueRef::bind(this));
            std_expected_int__int_::construct_error_62_int(
                LvalueRef::bind(this),
                RvalueRef::bind(error),
            );
        }
    }
}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_1(
        this: *mut Self,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) {
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_10)  , RvalueRef::bind( (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   )) ;
    }
}
static mut trivial__25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (false) });
static mut copies__27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other =  other.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) && ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) { swap((& mut ( * this ) . __base . anon_23 . value_ ).bind_lvalue(), (& mut ( * other ) . __base . anon_23 . value_ ).bind_lvalue()) ;
} else if ( ! ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ) && ( ! ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) ) { swap((&raw mut (*(&raw const ( * this ) . __base . anon_23 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue(), (&raw mut (*(&raw const ( * other ) . __base . anon_23 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue()) ;
} else if ! ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind(&raw mut ( * other ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) ;
} else { let mut error : Vec<libc::c_char> = std::mem::replace( &mut (*(&raw const ( * other ) . __base . anon_23 . error_ ).cast_mut().cast::<Vec<libc::c_char> >())  , vec![0]) ;
;
let _dtor_error = DestroyGuard::new(&raw mut error) ;
;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
match ::libcc2rs::catch::<()>(&["...", ], || unsafe { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut ( * this ) . __base . anon_23 . value_ ) , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut error ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut error ) , ) ;
}
    }
    pub unsafe fn operator_deref_28(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this).__base.anon_23.value_);
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    pub unsafe fn error_38(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_23.error_)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_23.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
    }
    pub unsafe fn operator_assign_19_int(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut i32;
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_int ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_21_const_char_ptr(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) -> LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn value_or_41_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this =  this.as_ptr() as *const std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other = other.as_ptr() as *mut i32;
        if std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this ) , ) { return ( * this ) . __base . anon_23 . value_ ;
}
        return (*other) as i32;
    }
    pub unsafe fn transform_error_48_class__lambda_at_optional_variant_expected_constexpr_cpp_51_28_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_expected_int__unsigned_long_ {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        if std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { return { let mut __v: std_expected_int__unsigned_long_  = ZeroInitialization::zero_init(); std_expected_int__unsigned_long_::constructor_10_1(&raw mut __v,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , LvalueRef::bind(& mut ( * this ) . __base . anon_23 . value_ )) ;
__v } ;
}
        return {
            let mut __v: std_expected_int__unsigned_long_ = ZeroInitialization::zero_init();
            std_expected_int__unsigned_long_::constructor_15_2(
                &raw mut __v,
                <std_cpp2rust_invoke_error_t>::default(),
                RvalueRef::bind(f),
                LvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_23.error_)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>()),
                ),
            );
            __v
        };
    }
    unsafe fn construct_value_61_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_3(
            LvalueRef::bind(&mut (*this).__base.anon_23.value_),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_5(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_23.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_int(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut i32;
        if std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { ( * this ) . __base . anon_23 . value_ =   * value   ;
} else { std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_int ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
}
    }
    unsafe fn assign_error_65_const_char_ptr(
        this: LvalueRef<Self>,
        error: RvalueRef<*const libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let error = error.as_ptr() as *mut *const libc::c_char;
        if ! ( std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { { let mut __tmp_1 = {   * error    }; let mut __s = ::std::slice::from_raw_parts( __tmp_1  , libc::strlen( __tmp_1  )).to_vec(); __s.push(0); ( *(&raw const ( * this ) . __base . anon_23 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()  ) = __s; } ;
} else { { let mut object : Vec<libc::c_char> = { let mut __tmp_2 = {   * error    }; std::slice::from_raw_parts( __tmp_2  , (0..).take_while(|&i| *(__tmp_2 ).add(i) != 0).count() + 1).to_vec() } ;
;
let _dtor_object = DestroyGuard::new(&raw mut object) ;
;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
}
impl std_expected_int__unsigned_long_ {
    pub unsafe fn constructor_10_1(this: *mut Self, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        std_cpp2rust_expected_storage_int__unsigned_long__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            LvalueRef::bind(args),
        );
    }
}
impl std_expected_int__unsigned_long_ {
    pub unsafe fn constructor_15_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<Generic>>,
        error: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let error = error.as_ptr() as *mut Vec<libc::c_char>;
        std_cpp2rust_expected_storage_int__unsigned_long__true_::constructor_5_2(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_error_t>::default(),
            RvalueRef::bind(f),
            LvalueRef::bind(error),
        );
    }
}
static mut trivial__37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copies__39: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__46: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_expected_int__unsigned_long_ {
    pub __base: std_cpp2rust_expected_storage_int__unsigned_long__true_,
}
impl std_expected_int__unsigned_long_ {
    pub unsafe fn error_40(this: RvalueRef<Self>) -> RvalueRef<u64> {
        let this = this.as_ptr() as *mut std_expected_int__unsigned_long_;
        return RvalueRef::bind(&mut (*this).__base.anon_36.error_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_void_ {
    pub __base: std_exception,
}
impl std_bad_expected_access_void_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_void_>(c"St19bad_expected_accessIvE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_void_, __base)
                as *mut std_bad_expected_access_void_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_expected_access_void_,
                __base
            )
                as *const std_bad_expected_access_void_))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_expected_access_void_>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_expected_access_void_,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_void_) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_void_>) {
        let __p = this.as_ptr() as *mut std_bad_expected_access_void_;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_void_ {
    unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_expected_access_void_>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_expected_access_void_;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_void_>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_expected_access_void_;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_void_::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_expected_access_void_;
        return c"bad access to std::expected without expected value".as_ptr();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_expected_access_int_ {
    pub __base: std_bad_expected_access_void_,
    error_: i32,
}
impl std_bad_expected_access_int_ {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_expected_access_int_>(c"St19bad_expected_accessIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_expected_access_void_>() {
                return (base_ptr!(__p, __base) as *mut std_bad_expected_access_void_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_expected_access_int_, __base.__base)
                as *mut std_bad_expected_access_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_expected_access_void_::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_expected_access_void_,
                __base
            )
                as *const std_bad_expected_access_void_))
        },
    };
}
impl std_bad_expected_access_int_ {
    unsafe fn delete_virtual(__p: *mut std_bad_expected_access_int_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_expected_access_int_>) {
        let __p = this.as_ptr() as *mut std_bad_expected_access_int_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_expected_access_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut error: i32) {
        std_bad_expected_access_void_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write(error);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_bad_expected_access_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_bad_expected_access_int_;
        std_bad_expected_access_void_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_bad_expected_access_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_expected_access_int_;
        std_bad_expected_access_void_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_expected_access_int_::__VTABLE_0));
        (&raw mut (*this).error_).write((*_a0).error_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unexpect_t {
    __empty: EmptyObject,
}
pub static mut unexpect_10: std::cell::LazyCell<std_unexpect_t> =
    std::cell::LazyCell::new(|| unsafe { <std_unexpect_t>::default() });
impl std_unexpected_int_ {}
impl std_unexpected_const_char_ptr_ {}
impl std_unexpected_const_char_ptr_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_expected_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_expected_unusable_false_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_value_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_error_t {
    __empty: EmptyObject,
}
pub static mut cpp2rust_is_trivial_in_expected_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_in_expected_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_int__int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_11).write(anon_11 { value_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__int__true_ {
    pub unsafe fn constructor_4_2(this: *mut Self, mut _a0: std_unexpect_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_11).write(anon_11 { error_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_11 {
    pub none_: libc::c_char,
    pub value_: i32,
    pub error_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_storage_int__int__true_ {
    pub anon_11: anon_11,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__int__true_ {}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_4_1(this: *mut Self, mut _a0: std_unexpect_t , args: RvalueRef<*const libc::c_char >, ) { let args =  args.as_ptr() as *mut *const libc::c_char  ; (&raw mut (*this).anon_23).write(anon_23 { error_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_3 = {   * args    }; std::slice::from_raw_parts( __tmp_3  , (0..).take_while(|&i| *(__tmp_3 ).add(i) != 0).count() + 1).to_vec() } ) } ); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_23 {
    pub none_: libc::c_char,
    pub value_: i32,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_23 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_23: anon_23,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_int__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_23 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_23));
} }
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: LvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_36).write(anon_36 { value_: (*args) });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
}
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    pub unsafe fn constructor_5_2(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_error_t,
        f: RvalueRef<FnPtr<Generic>>,
        error: LvalueRef<Vec<libc::c_char>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let error = error.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).anon_36).write(anon_36 {
            error_: __invoke_7(RvalueRef::bind(f), LvalueRef::bind(error)),
        });
        (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_36 {
    pub none_: libc::c_char,
    pub value_: i32,
    pub error_: u64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_expected_storage_int__unsigned_long__true_ {
    pub anon_36: anon_36,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_int__unsigned_long__true_ {}
impl std_expected_int__int_ {}
impl std_expected_int__int_ {}
impl std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_int__unsigned_long_ {}
impl std_expected_int__unsigned_long_ {}
pub unsafe fn swap_63(
    a: LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a =  a.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let b =  b.as_ptr() as *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
impl std_optional_int_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_int__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__65: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_deref_24(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_optional_int_;
        return LvalueRef::bind(&(*this).__base.anon_64.value_);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional_int_;
        return (*this).__base.has_value_;
    }
    pub unsafe fn value_30(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_optional_int_;
        std_optional_int_::check(LvalueRef::bind(this));
        return LvalueRef::bind(&(*this).__base.anon_64.value_);
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_optional_int_;
        if !((*this).__base.has_value_) {
            std::process::abort();
        }
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: *const [libc::c_char; 3]) {
        std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , value ) ;
    }
}
static mut trivial__68: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn and_then_36_class__lambda_at_optional_variant_expected_constexpr_cpp_56_23_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_optional_unsigned_long_ {
        let this =  this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        const _: () = assert!(
            true,
            "cpp2rust_is_optional<__remove_cvref_t<Result>>::value"
        );;
        if (*this).__base.has_value_ {
            return __invoke_8(
                RvalueRef::bind(f),
                LvalueRef::bind(
                    &mut (*(&raw const (*this).__base.anon_67.value_)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>()),
                ),
            );
        }
        return {
            let mut __v: std_optional_unsigned_long_ = ZeroInitialization::zero_init();
            std_optional_unsigned_long_::constructor_1(&raw mut __v);
            __v
        };
    }
}
impl std_optional_unsigned_long_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: RvalueRef<u64>) {
        let value = value.as_ptr() as *mut u64;
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_optional_unsigned_long_ {
    pub unsafe fn constructor_6_2(this: *mut Self, value: RvalueRef<i32>) {
        let value = value.as_ptr() as *mut i32;
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_2_2(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0),
            RvalueRef::bind(value),
        );
    }
}
impl std_optional_unsigned_long_ {
    unsafe fn constructor_11_3(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<Generic>>,
        value: RvalueRef<u64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let value = value.as_ptr() as *mut u64;
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_3_3(
            &raw mut (*this).__base,
            <std_cpp2rust_invoke_t>::default(),
            RvalueRef::bind(f),
            RvalueRef::bind(value),
        );
    }
}
static mut trivial__71: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_unsigned_long_ {
    pub __base: std_cpp2rust_optional_storage_unsigned_long__true_,
}
impl std_optional_unsigned_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_unsigned_long__true_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<u64> {
        let this = this.as_ptr() as *mut std_optional_unsigned_long_;
        return LvalueRef::bind(&mut (*this).__base.anon_70.value_);
    }
    pub unsafe fn transform_41_class__lambda_at_optional_variant_expected_constexpr_cpp_57_27_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> std_optional_unsigned_long_ {
        let this = this.as_ptr() as *mut std_optional_unsigned_long_;
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        if (*this).__base.has_value_ {
            return {
                let mut __v: std_optional_unsigned_long_ = ZeroInitialization::zero_init();
                std_optional_unsigned_long_::constructor_11_3(
                    &raw mut __v,
                    <std_cpp2rust_invoke_t>::default(),
                    RvalueRef::bind(f),
                    RvalueRef::bind(&mut (*this).__base.anon_70.value_),
                );
                __v
            };
        }
        return {
            let mut __v: std_optional_unsigned_long_ = ZeroInitialization::zero_init();
            std_optional_unsigned_long_::constructor_1(&raw mut __v);
            __v
        };
    }
    pub unsafe fn or_else_45_class__lambda_at_optional_variant_expected_constexpr_cpp_58_25_(
        this: RvalueRef<Self>,
        f: RvalueRef<FnPtr<fn() -> std_optional_unsigned_long_>>,
    ) -> std_optional_unsigned_long_ {
        let this = this.as_ptr() as *mut std_optional_unsigned_long_;
        let f = f.as_ptr() as *mut FnPtr<fn() -> std_optional_unsigned_long_>;
        if (*this).__base.has_value_ {
            return *this;
        }
        return (*f).call();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_64).write(anon_64 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_64 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_64: anon_64,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_64).write(anon_64 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t , args: *const [ libc::c_char ; 3] , ) { (&raw mut (*this).anon_67).write(anon_67 { value_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_4 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_4  , (0..).take_while(|&i| *(__tmp_4 ).add(i) != 0).count() + 1).to_vec() } ) } ); (&raw mut (*this).has_value_).write(true ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_67 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_67 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_67: anon_67,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if ( * this ) . has_value_ { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_67 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_67));
} }
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<u64>) {
        let args = args.as_ptr() as *mut u64;
        (&raw mut (*this).anon_70).write(anon_70 { value_: (*args) });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_in_place_t, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).anon_70).write(anon_70 {
            value_: ((*args) as u64),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut _a0: std_cpp2rust_invoke_t,
        f: RvalueRef<FnPtr<Generic>>,
        value: RvalueRef<u64>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<Generic>;
        let value = value.as_ptr() as *mut u64;
        (&raw mut (*this).anon_70).write(anon_70 {
            value_: __invoke_9(RvalueRef::bind(f), RvalueRef::bind(value)),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_70 {
    pub none_: libc::c_char,
    pub value_: u64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub anon_70: anon_70,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_unsigned_long__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_70).write(anon_70 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_unsigned_long_ {}
impl std_optional_unsigned_long_ {}
impl std_optional_unsigned_long_ {}
pub static mut disable_sized_range_73: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut variant_npos_74: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__double_ {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<f64>) {
        let value = value.as_ptr() as *mut f64;
        std___cpp2rust_variant_storage_true__int__double_::constructor_2_1(
            &raw mut (*this).__base,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_2),
            RvalueRef::bind(value),
        );
    }
}
static mut __trivial_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_80: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_82: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_int__double_ {
    pub __base: std___cpp2rust_variant_storage_true__int__double_,
}
impl std_variant_int__double_ {
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_variant_int__double_;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_variant_int__double_;
        return if std_variant_int__double_::valueless_by_exception(LvalueRef::bind(this)) {
            18446744073709551615 as usize
        } else {
            (*this).__base.__index as usize
        };
    }
}
pub unsafe fn __cpp2rust_index_among_86() -> usize {
    {
        return (1_usize).wrapping_add(__cpp2rust_index_among_87() as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_index_among_87() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_77: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_76: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_true__int__double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(unsafe { std::mem::zeroed() });
        std___cpp2rust_union_true__double_::construct_1(
            &raw mut (*this).rest,
            *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1),
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__int__double_ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: std___cpp2rust_union_true__double_,
}
impl std___cpp2rust_union_true__int__double_ {}
impl std___cpp2rust_union_true__double_ {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        this.write(std___cpp2rust_union_true__double_ { first: (*args) });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__double_ {
    pub none: libc::c_char,
    pub first: f64,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__double_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_93(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__int__double_;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_94(LvalueRef::bind(&(*all).rest))).as_ptr() as *const f64,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_94(
    all: LvalueRef<Const<std___cpp2rust_union_true__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_true__double_;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__double_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_ptr() as *mut f64;
        std___cpp2rust_union_true__int__double_::construct_1(
            &raw mut (*this).__all,
            index,
            RvalueRef::bind(args),
        );
        (&raw mut (*this).__index).write(1_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__int__double_ {
    pub __all: std___cpp2rust_union_true__int__double_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__double_ {}
impl std_variant_int__double_ {}
pub unsafe fn get_95(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.as_ptr() as *const std_variant_int__double_;
    if (std_variant_int__double_::index(LvalueRef::bind(&raw const (*v)))) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (__cpp2rust_alternative_93(LvalueRef::bind(&(*v).__base.__all))).as_ptr() as *const f64,
    );
}
pub unsafe fn get_96(v: LvalueRef<Const<std_variant_int__double_>>) -> LvalueRef<Const<f64>> {
    let v = v.as_ptr() as *const std_variant_int__double_;
    return LvalueRef::bind((get_95(LvalueRef::bind(v))).as_ptr() as *const f64);
}
pub unsafe fn constant_optional_97() {
    object!(o, std_optional_int_, |o| {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        std_optional_int_::constructor_6_1(o, RvalueRef::bind(temporary!(__tmp_5 = 3)))
    });
    const _: () = assert!(true, "*o == 3 && o.has_value()");;
    object!(n, std_optional_int_::constructor_1());
    const _: () = assert!(true, "!n");;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_optional_int_::value_30(LvalueRef::bind(&raw const o))).as_ptr() as *const i32),
    );
}
pub unsafe fn constant_variant_98() {
    object!(v, std_variant_int__double_, |v| {
        temporary!(__tmp_6: f64 = ZeroInitialization::zero_init());
        std_variant_int__double_::constructor_4_1(v, RvalueRef::bind(temporary!(__tmp_6 = 2.5_f64)))
    });
    const _: () = assert!(true, "std::get<1>(v) == 2.5 && v.index() == 1");;
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        *((get_96(LvalueRef::bind(&v))).as_ptr() as *const f64),
    );
}
pub unsafe fn constant_expected_99() {
    object!(e, std_expected_int__int_, |e| {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        std_expected_int__int_::constructor_7_1(e, RvalueRef::bind(temporary!(__tmp_7 = 5)))
    });
    const _: () = assert!(true, "e.value() == 5");;
    object!(u, std_expected_int__int_, |u| {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std_unexpected_int_ = ZeroInitialization::zero_init());
        std_expected_int__int_::constructor_9_2(
            u,
            RvalueRef::bind(temporary!(
                __tmp_8,
                std_unexpected_int_::constructor_3_1(
                    &raw mut __tmp_8,
                    RvalueRef::bind(temporary!(__tmp_9 = 2))
                )
            )),
        )
    });
    const _: () = assert!(true, "u.error() == 2");;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_expected_int__int_::operator_deref_27(LvalueRef::bind(&raw const e))).as_ptr()
            as *const i32),
    );
}
pub unsafe fn assigned_expected_100() {
    object!(
        e,
        std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |e| {
            temporary!(__tmp_10: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(e, RvalueRef::bind(temporary!(__tmp_10, std_unexpected_const_char_ptr_::constructor_3_1(&raw mut __tmp_10, & std::mem::transmute(*b"x\0") ) ) ))
        }
    );
    libc:: printf ( c"%d %s\n" .as_ptr() as *const libc::c_char ,     std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const e ) , ) as i32     ,   (  * ((std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::error_38 ( LvalueRef::bind(&raw mut e ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   , ) ;
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = 5);
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_int ( LvalueRef::bind(&raw mut e ) , RvalueRef ::bind ( & mut __tmp_11 ) , )
        }
    };
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_28 ( LvalueRef::bind(&raw mut e ) , ) ).as_ptr() as *mut i32 )     , ) ;
    {
        temporary!(__tmp_12: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_12,
                std_unexpected_const_char_ptr_::constructor_3_2(
                    &raw mut __tmp_12,
                    &std::mem::transmute(*b"yy\0")
                )
            );
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_21_const_char_ptr ( LvalueRef::bind(&raw mut e ) , RvalueRef ::bind ( & mut __tmp_12 ) , )
        }
    };
    {
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_13 = 7);
            std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::value_or_41_int ( LvalueRef::bind(&raw const e ) , RvalueRef ::bind ( & mut __tmp_13 ) , )
        })
    };
    let t: i32 = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            object!(e, std_expected_int__int_, |e| {
                temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
                std_expected_int__int_::constructor_7_1(
                    e,
                    RvalueRef::bind(temporary!(__tmp_14 = 1)),
                )
            });
            {
                temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_15: std_unexpected_int_ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_15,
                        std_unexpected_int_::constructor_3_1(
                            &raw mut __tmp_15,
                            RvalueRef::bind(temporary!(__tmp_16 = 3))
                        )
                    );
                    std_expected_int__int_::operator_assign_21_int(
                        LvalueRef::bind(&raw mut e),
                        RvalueRef::bind(&mut __tmp_15),
                    )
                }
            };
            return *((std_expected_int__int_::error_38(LvalueRef::bind(&raw mut e))).as_ptr()
                as *mut i32);
        }
    })
    .call();
    const _: () = assert!(true, "t == 3");;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, t);
    {
        let _a: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut e ;
        let _b: *mut std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___  = & mut e ;
        swap_63(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
    {
        temporary!(__tmp_18: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_expected_int__unsigned_long_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     (   (   * ((std_expected_int__unsigned_long_::error_40 ( RvalueRef::bind(&mut ( * (temporary!(__tmp_17 =   { let __object = &raw mut e ; temporary!(__tmp_18 = lambda! ( Generic , { } , | s : ParameterObject<Vec<libc::c_char> > , | -> usize { let s =  s.as_ptr() as *mut Vec<libc::c_char>  ; return  (  * s   ).len() - 1  ;
} ) ); std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::transform_error_48_class__lambda_at_optional_variant_expected_constexpr_cpp_51_28_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_18 ) , ) }   ) ) ) ) , ) ).as_ptr() as *mut u64 )   ) == ( 2_u64 )   ) as i32     , )
    };
}
pub unsafe fn monadic_optional_101() {
    object!(o, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(& std::mem::transmute(*b"ab\0") ));
    let mut r: std_optional_unsigned_long_ = {
        temporary!(__tmp_21: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_optional_unsigned_long_ = ZeroInitialization::zero_init());
        temporary!(__tmp_23: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_optional_unsigned_long_ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: FnPtr<fn() -> std_optional_unsigned_long_ > = ZeroInitialization::zero_init());
        {
            let __object = &mut (*(temporary!(
                __tmp_19 = {
                    let __object = &mut (*(temporary!(
                        __tmp_20 = {
                            let __object = &raw mut o;
                            temporary!(__tmp_21 = lambda! ( Generic , { } , | s: LvalueRef<Vec<libc::c_char> >, | -> std_optional_unsigned_long_ { let s =  s.as_ptr() as *mut Vec<libc::c_char>  ; return { temporary!(__tmp_22: u64 = ZeroInitialization::zero_init());{ let mut __v: std_optional_unsigned_long_  = ZeroInitialization::zero_init(); std_optional_unsigned_long_::constructor_6_1(&raw mut __v, RvalueRef::bind(temporary!(__tmp_22 =   (  (  * s   ).len() - 1  ) as u64   ) )) ;
__v } } ;
} ) );
                            std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::and_then_36_class__lambda_at_optional_variant_expected_constexpr_cpp_56_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_21 ) , )
                        }
                    )));
                    temporary!(
                        __tmp_23 = lambda!(Generic, {}, |mut n: u64| -> u64 {
                            return (n).wrapping_mul(2_u64);
                        })
                    );
                    std_optional_unsigned_long_::transform_41_class__lambda_at_optional_variant_expected_constexpr_cpp_57_27_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_23 ) , )
                }
            )));
            temporary!(
                __tmp_24 = FnPtr::<fn() -> std_optional_unsigned_long_>::new(
                    || -> std_optional_unsigned_long_ {
                        unsafe {
                            return {
                                temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
                                {
                                    let mut __v: std_optional_unsigned_long_ =
                                        ZeroInitialization::zero_init();
                                    std_optional_unsigned_long_::constructor_6_2(
                                        &raw mut __v,
                                        RvalueRef::bind(temporary!(__tmp_25 = 1)),
                                    );
                                    __v
                                }
                            };
                        }
                    }
                )
            );
            std_optional_unsigned_long_::or_else_45_class__lambda_at_optional_variant_expected_constexpr_cpp_58_25_ ( RvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_24 ) , )
        }
    };
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        *((std_optional_unsigned_long_::operator_deref_25(LvalueRef::bind(&raw mut r))).as_ptr()
            as *mut u64),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    constant_optional_97();
    constant_variant_98();
    constant_expected_99();
    assigned_expected_100();
    monadic_optional_101();
    0
}
pub unsafe fn raw_address_102(object: LvalueRef<i32>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut i32;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_103(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_4(mut location: *mut i32, args: RvalueRef<i32>) -> *mut i32 {
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut i32 = (raw_address_102(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_6(
    mut location: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_103(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const trivial__12);
    std::cell::LazyCell::force(&*&raw const copies__14);
    std::cell::LazyCell::force(&*&raw const moves__16);
    std::cell::LazyCell::force(&*&raw const copy_assigns__18);
    std::cell::LazyCell::force(&*&raw const move_assigns__21);
    std::cell::LazyCell::force(&*&raw const trivial__25);
    std::cell::LazyCell::force(&*&raw const copies__27);
    std::cell::LazyCell::force(&*&raw const moves__29);
    std::cell::LazyCell::force(&*&raw const copy_assigns__31);
    std::cell::LazyCell::force(&*&raw const move_assigns__34);
    std::cell::LazyCell::force(&*&raw const trivial__37);
    std::cell::LazyCell::force(&*&raw const copies__39);
    std::cell::LazyCell::force(&*&raw const moves__41);
    std::cell::LazyCell::force(&*&raw const copy_assigns__43);
    std::cell::LazyCell::force(&*&raw const move_assigns__46);
    std::cell::LazyCell::force(&*&raw const unexpect_10);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_13);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_26);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_38);
    std::cell::LazyCell::force(&*&raw const trivial__65);
    std::cell::LazyCell::force(&*&raw const trivial__68);
    std::cell::LazyCell::force(&*&raw const trivial__71);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_66);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_69);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_72);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_73);
    std::cell::LazyCell::force(&*&raw const variant_npos_74);
    std::cell::LazyCell::force(&*&raw const __trivial_75);
    std::cell::LazyCell::force(&*&raw const __copies_78);
    std::cell::LazyCell::force(&*&raw const __moves_80);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_82);
    std::cell::LazyCell::force(&*&raw const __move_assigns_84);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_77);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_76);
}
