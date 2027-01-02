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
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_construct_2(object: LvalueRef<N>, args: RvalueRef<N>) {
    let object = object.as_ptr() as *mut N;
    let args = args.as_ptr() as *mut N;
    construct_at_3(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_4(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    construct_at_5(object, RvalueRef::bind(args));
}
impl std_unexpected_const_char_ptr_ {
    pub unsafe fn constructor_3_1(this: *mut Self, error: *const [libc::c_char; 4]) {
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
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_9_1(
        this: *mut Self,
        other: RvalueRef<std_unexpected_const_char_ptr_>,
    ) {
        let other = other.as_ptr() as *mut std_unexpected_const_char_ptr_;
        std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut unexpect_6)  , RvalueRef::bind( (std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut *const libc::c_char   )) ;
    }
}
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_10_2(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: *const [libc::c_char; 3],
    ) {
        std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , args ) ;
    }
}
static mut trivial__9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) });
static mut copies__12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut moves__15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut copy_assigns__18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
static mut move_assigns__23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && ((true) || (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other =  other.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) && ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) { swap((&raw mut (*(&raw const ( * this ) . __base . anon_7 . value_ ).cast_mut().cast::<N >()) ).bind_lvalue(), (&raw mut (*(&raw const ( * other ) . __base . anon_7 . value_ ).cast_mut().cast::<N >()) ).bind_lvalue()) ;
} else if ( ! ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ) && ( ! ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) ) ) { swap((&raw mut (*(&raw const ( * this ) . __base . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue(), (&raw mut (*(&raw const ( * other ) . __base . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ).bind_lvalue()) ;
} else if ! ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind(&raw mut ( * other ) ) , LvalueRef ::bind ( & mut ( * this ) ) , ) ;
} else { let mut error : Vec<libc::c_char> = std::mem::replace( &mut (*(&raw const ( * other ) . __base . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >())  , vec![0]) ;
;
let _dtor_error = DestroyGuard::new(&raw mut error) ;
;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
match ::libcc2rs::catch::<()>(&["...", ], || unsafe { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut (*(&raw const ( * this ) . __base . anon_7 . value_ ).cast_mut().cast::<N >()) ) , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut ( * other ) ) , RvalueRef ::bind ( & mut error ) , ) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut error ) , ) ;
}
    }
    pub unsafe fn operator_arrow_26(this: LvalueRef<Self>) -> *mut N {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return &raw mut (*(&raw const (*this).__base.anon_7.value_)
            .cast_mut()
            .cast::<N>());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return ((*this).__base.state_ as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    unsafe fn clear(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let mut state: std_cpp2rust_expected_state = (*this).__base.state_;
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_none;
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            <N as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).__base.anon_7.value_)
                    .cast_mut()
                    .cast::<N>()),
            ));
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_7.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
    }
    pub unsafe fn operator_assign_19_struct_N(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut N;
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_struct_N ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn construct_value_61_struct_N(this: LvalueRef<Self>, args: RvalueRef<N>) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut N;
        __cpp2rust_construct_2(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_7.value_)
                    .cast_mut()
                    .cast::<N>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_value;
    }
    unsafe fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_4(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_7.error_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.state_ = std_cpp2rust_expected_state_cpp2rust_expected_error;
    }
    unsafe fn assign_value_64_struct_N(this: LvalueRef<Self>, value: RvalueRef<N>) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *mut N;
        if std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { assign!((*(&raw const ( * this ) . __base . anon_7 . value_ ).cast_mut().cast::<N >())  = RvalueRef(  * value   )) ;
} else { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
}
    }
    unsafe fn assign_value_64_const_struct_N_ref(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<N>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const N;
        if std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) { assign!((*(&raw const ( * this ) . __base . anon_7 . value_ ).cast_mut().cast::<N >())  =   * value   ) ;
} else { { object!(object, N::constructor_2(LvalueRef::bind(value ))); ;
;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
    unsafe fn assign_error_65_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let error = error.as_ptr() as *const Vec<libc::c_char>;
        if ! ( std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { {(*(&raw const ( * this ) . __base . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) =  (  * error   ).clone()  ;
} ;
} else { { let mut object : Vec<libc::c_char> = (  * error   ).clone() ;
;
let _dtor_object = DestroyGuard::new(&raw mut object) ;
;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this ) , ) ;
std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut object ) , ) ;
} }
    }
}
impl CopyAssignable
    for std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
    ) -> LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this =  this.as_ptr() as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let other =  other.as_ptr() as *const std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(&raw const ( * other ) ) , ) { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_const_struct_N_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_7 . value_ ).cast_mut().cast::<N >()) ) , ) ;
} else { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) ) , ) ;
}
        return LvalueRef::bind(&mut (*this));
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
pub static mut unexpect_6: std::cell::LazyCell<std_unexpect_t> =
    std::cell::LazyCell::new(|| unsafe { <std_unexpect_t>::default() });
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
pub static mut cpp2rust_is_trivial_in_expected_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_in_expected_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_in_place_t , args: *const [ libc::c_char ; 3] , ) { (&raw mut (*this).anon_7).write(unsafe { std::mem::zeroed() }); { temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());N::constructor_1((&raw const (*(&raw mut (*this).anon_7)).value_).cast_mut().cast::<N >(), ParameterObject::bind(temporary!(__tmp_0 = { let mut __tmp_1 = { ( * args ) .as_ptr()  }; std::slice::from_raw_parts( __tmp_1  , (0..).take_while(|&i| *(__tmp_1 ).add(i) != 0).count() + 1).to_vec() } )) ) } ;
(&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_4_1(this: *mut Self, mut _a0: std_unexpect_t , args: RvalueRef<*const libc::c_char >, ) { let args =  args.as_ptr() as *mut *const libc::c_char  ; (&raw mut (*this).anon_7).write(anon_7 { error_ : ::std::mem::ManuallyDrop::new ( { let mut __tmp_2 = {   * args    }; std::slice::from_raw_parts( __tmp_2  , (0..).take_while(|&i| *(__tmp_2 ).add(i) != 0).count() + 1).to_vec() } ) } ); (&raw mut (*this).state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_7 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<N>,
    pub error_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_7 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub anon_7: anon_7,
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_value as i32   )   { <N as Destructible>::destroy ( LvalueRef::bind(&raw mut (*(&raw const ( * this ) . anon_7 . value_ ).cast_mut().cast::<N >()) ) , ) ;
} else if   (   ( * this ) . state_ as i32   ) == (   std_cpp2rust_expected_state_cpp2rust_expected_error as i32   )   { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_7 . error_ ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_7));
} }
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub unsafe fn swap_36(
    a: LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = a.as_ptr()
        as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    let b = b.as_ptr()
        as *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___;
    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
pub static mut disable_sized_range_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N {
    pub n: Vec<libc::c_char>,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*s), vec![0]));
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<N>>) {
        let o = o.as_ptr() as *const N;
        (&raw mut (*this).n).write(((*o).n).clone());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<N>) {
        let o = o.as_ptr() as *mut N;
        (&raw mut (*this).n).write(std::mem::replace(&mut (*o).n, vec![0]));
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        libc::printf(
            c"-%s\n".as_ptr() as *const libc::c_char,
            ((*this).n).as_ptr(),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
pub unsafe fn make_38(
    __return: *mut std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    mut i: i32,
) {
    if (i) < (0) {
        {
            temporary!(__tmp_3: std_unexpected_const_char_ptr_ = ZeroInitialization::zero_init());
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return, RvalueRef::bind(temporary!(__tmp_3, std_unexpected_const_char_ptr_::constructor_3_1(&raw mut __tmp_3, & std::mem::transmute(*b"neg\0") ) ) ))
        };
        return;
    }
    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , & std::mem::transmute(*b"n1\0") ) ;
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::puts(c"A".as_ptr());
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| make_38(a, 1,)
        );
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_4,
                    N::constructor_1(
                        &raw mut __tmp_4,
                        ParameterObject::bind(temporary!(
                            __tmp_5 = std::slice::from_raw_parts(
                                c"fresh".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(&raw mut a ) , RvalueRef ::bind ( & mut __tmp_4 ) , )
            }
        };
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (( * std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut a ) , ) ) . n ).as_ptr()   , ) ;
    }
    libc::puts(c"B".as_ptr());
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| make_38(a, -1_i32,)
        );
        object!(
            b,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| make_38(b, 1,)
        );
        assign!(a = b);
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_6,
                    N::constructor_1(
                        &raw mut __tmp_6,
                        ParameterObject::bind(temporary!(
                            __tmp_7 = std::slice::from_raw_parts(
                                c"fresh".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(&raw mut a ) , RvalueRef ::bind ( & mut __tmp_6 ) , )
            }
        };
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (( * std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut a ) , ) ) . n ).as_ptr()   , ) ;
    }
    libc::puts(c"C".as_ptr());
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| make_38(a, 1,)
        );
        object!(
            b,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| make_38(b, -1_i32,)
        );
        swap_36(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b));
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (( * std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut b ) , ) ) . n ).as_ptr()   , ) ;
        {
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_8,
                    N::constructor_1(
                        &raw mut __tmp_8,
                        ParameterObject::bind(temporary!(
                            __tmp_9 = std::slice::from_raw_parts(
                                c"fresh".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_8 ) , )
            }
        };
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (( * std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(&raw mut b ) , ) ) . n ).as_ptr()   , ) ;
    }
    libc::puts(c"D".as_ptr());
    {
        let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"abc".as_ptr(),
            (0..)
                .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec();
        let _dtor_s = DestroyGuard::new(&raw mut s);
        object!(n, N, |n| {
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            N::constructor_1(n, ParameterObject::bind(temporary!(__tmp_10 = (s).clone())))
        });
        {
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: N = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_11,
                    N::constructor_1(
                        &raw mut __tmp_11,
                        ParameterObject::bind(temporary!(
                            __tmp_12 = std::slice::from_raw_parts(
                                c"fresh".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"fresh".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    )
                );
                assign!(n = RvalueRef(__tmp_11))
            }
        };
        libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (n.n).as_ptr());
    }
    0
}
pub unsafe fn raw_address_39(object: LvalueRef<N>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut N;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_40(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_3(mut location: *mut N, args: RvalueRef<N>) -> *mut N {
    let args = args.as_ptr() as *mut N;
    {
        return {
            let __p: *mut N = (raw_address_39(LvalueRef::bind(&mut (*location)))).cast();
            N::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_5(
    mut location: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_40(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl Constructor<(RvalueRef<Self>,)> for N {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        N::constructor_3(__return, RvalueRef::bind(args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl MoveAssignable
    for std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const trivial__9);
    std::cell::LazyCell::force(&*&raw const copies__12);
    std::cell::LazyCell::force(&*&raw const moves__15);
    std::cell::LazyCell::force(&*&raw const copy_assigns__18);
    std::cell::LazyCell::force(&*&raw const move_assigns__23);
    std::cell::LazyCell::force(&*&raw const unexpect_6);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_10);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_in_expected_11);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_37);
}
