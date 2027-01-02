#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn make_array_1(
    __return: *mut [i32; 3],
    t__0: RvalueRef<i32>,
    t__1: RvalueRef<i32>,
    t__2: RvalueRef<i32>,
) {
    let t__0 = t__0.as_ptr() as *mut i32;
    let t__1 = t__1.as_ptr() as *mut i32;
    let t__2 = t__2.as_ptr() as *mut i32;
    __return.write([*t__0, *t__1, *t__2]);
    return;
}
pub unsafe fn gcd_2(mut m: i32, mut n: i32) -> i32 {
    const _: () = assert!(true, "is_integral<M>::value && is_integral<N>::value");;
    const _: () = assert!(
        true,
        "!is_same<remove_cv_t<M>, bool>::value &&\n                    !is_same<remove_cv_t<N>, bool>::value"
    );;
    let mut a: i32 = if (m) < (0) { -(m as i32) } else { m as i32 };
    let mut b: i32 = if (n) < (0) { -(n as i32) } else { n as i32 };
    'loop_: while (b) != (0) {
        let mut rest: i32 = (a) % (b);
        a = b;
        b = rest;
    }
    return a;
}
pub unsafe fn lcm_3(mut m: i32, mut n: i32) -> i32 {
    if ((m) == (0)) || ((n) == (0)) {
        return 0;
    }
    let mut product: i32 = ((m as i32) / (gcd_2(m, n))) * (n);
    return if (product) < (0) { -product } else { product };
}
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_2_1(this: *mut Self, t_: RvalueRef<Vec<libc::c_char>>) {
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_4)  , RvalueRef::bind(t_ )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_1(&raw mut (*this).__base) ;
    }    pub unsafe fn operator_assign_8 ( this: LvalueRef<Self> , mut _a0 : std_experimental_nullopt_t , ) -> LvalueRef<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this =  this.as_ptr() as *mut std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return   (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ).as_ptr() as *mut Vec<libc::c_char>     ;
    }
    pub unsafe fn operator_deref_17(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
    }
    pub unsafe fn operator_deref_18(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *mut std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        _a0: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_5(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: RvalueRef<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_6(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn value_or_26_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        u_: *const [libc::c_char; 5],
    ) {
        let this =  this.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        const _: () = assert!(
            true,
            "__and_<is_copy_constructible<_Tp>,\n\t\t\t       is_convertible<_Up&&, _Tp>>()"
        );;
        if std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) { __return .write ( (  * ((std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *const Vec<libc::c_char> )   ).clone() ) ;
return ;
;
} else { __return .write ( { let mut tmp_0_ = { ( * u_ ) .as_ptr()  }; std::slice::from_raw_parts( tmp_0_  , (0..).take_while(|&i| *(tmp_0_ ).add(i) != 0).count() + 1).to_vec() } ) ;
return ;
;
}
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_4: std::cell::LazyCell<std_experimental_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_experimental_in_place_t>::default() });
pub type std_experimental_nullopt_t__Construct = i32;
pub const std_experimental_nullopt_t__Construct__Token: std_experimental_nullopt_t__Construct = 0;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_experimental_nullopt_t {
    __empty: EmptyObject,
}
impl std_experimental_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: std_experimental_nullopt_t__Construct) {}
}
pub static mut nullopt_7: std::cell::LazyCell<std_experimental_nullopt_t> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std_experimental_nullopt_t = ZeroInitialization::zero_init();
            std_experimental_nullopt_t::constructor_1(
                &raw mut __v,
                std_experimental_nullopt_t__Construct__Token,
            );
            __v
        }
    });
impl std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, mut _a0: std_experimental_in_place_t , args_: RvalueRef<Vec<libc::c_char> >, ) { let args_ =  args_.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).anon_5).write(anon_5 { _M_payload : ::std::mem::ManuallyDrop::new ( std::mem::replace( &mut ( * args_ )  , vec![0]) ) } ); (&raw mut (*this)._M_engaged).write(true ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental__Optional_base_std_basic_string_char____Empty_byte {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_5 {
    pub _M_empty: std_experimental__Optional_base_std_basic_string_char____Empty_byte,
    pub _M_payload: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_5 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    anon_5: anon_5,
    _M_engaged: bool,
}
impl std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).anon_5).write(anon_5 { _M_empty : <std_experimental__Optional_base_std_basic_string_char____Empty_byte >::default() } ); (&raw mut (*this)._M_engaged).write(false ); } pub unsafe fn constructor_5(this: *mut Self, other_: LvalueRef<Const<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>, ) { let other_ =  other_.as_ptr() as *const std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; (&raw mut (*this).anon_5).write(<anon_5 >::default() ); (&raw mut (*this)._M_engaged).write(false ); if ( * other_ ) . _M_engaged { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(&raw const ( * other_ ) ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
} } pub unsafe fn constructor_6(this: *mut Self, other_: RvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >, ) { let other_ =  other_.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; (&raw mut (*this).anon_5).write(<anon_5 >::default() ); (&raw mut (*this)._M_engaged).write(false ); if ( * other_ ) . _M_engaged { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(&raw mut ( * other_ ) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
} } unsafe fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; return ( * this ) . _M_engaged ;
} unsafe fn _M_get_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; return LvalueRef ::bind ( & mut (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) ) ;
} unsafe fn _M_get_12 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this =  this.as_ptr() as *const std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; return LvalueRef ::bind ( & (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) ) ;
} unsafe fn _M_destruct ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; ( * this ) . _M_engaged = false ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; if ( * this ) . _M_engaged { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_destruct ( LvalueRef::bind(this ) , ) ;
} } unsafe fn _M_construct_13_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args_: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; let args_ =  args_.as_ptr() as *const Vec<libc::c_char>  ; { let __p: *mut Vec<libc::c_char>  = (  (&raw mut (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) ) as *mut ::libc::c_void   ).cast(); (__p).write((  * args_   ).clone() ) ;
__p } ;
( * this ) . _M_engaged = true ;
} unsafe fn _M_construct_13_class_std_basic_string_char_ ( this: LvalueRef<Self> , args_: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; let args_ =  args_.as_ptr() as *mut Vec<libc::c_char>  ; { let __p: *mut Vec<libc::c_char>  = (  (&raw mut (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) ) as *mut ::libc::c_void   ).cast(); (__p).write(std::mem::replace( &mut ( * args_ )  , vec![0]) ) ;
__p } ;
( * this ) . _M_engaged = true ;
} }
impl CopyAssignable for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>, ) -> LvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; let other_ =  other_.as_ptr() as *const std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; if ( ( * this ) . _M_engaged ) && ( ( * other_ ) . _M_engaged ) { match ( ((std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,  ((std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(&raw const ( * other_ ) ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char>  ,) { (tmp_1_, tmp_2_,) => { {( * tmp_1_ ) =  (  * tmp_2_   ).clone()  ;
} } } ;
} else { if ( * other_ ) . _M_engaged { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(&raw const ( * other_ ) ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
} else { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(this ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >, ) -> LvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; let other_ =  other_.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; if ( ( * this ) . _M_engaged ) && ( ( * other_ ) . _M_engaged ) { match ( ((std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,  ((std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(&raw mut ( * other_ ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (tmp_3_, tmp_4_,) => { {( * tmp_3_ ) = std::mem::replace( &mut ( * tmp_4_ )  , vec![0]) ;
} } } ;
} else { if ( * other_ ) . _M_engaged { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(&raw mut ( * other_ ) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
} else { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(this ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; if ( * this ) . _M_engaged { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*(&raw const ( * this ) . anon_5 . _M_payload ).cast_mut().cast::<Vec<libc::c_char> >()) )) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_5));
} }
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub unsafe fn operator_eq_8(
    lhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    rhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> bool {
    let lhs_ =  lhs_.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let rhs_ =  rhs_.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return (   (   std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const ( * lhs_ ) ) , ) as i32   ) == (   std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const ( * rhs_ ) ) , ) as i32   )   ) && (   ( ! ( std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const ( * lhs_ ) ) , ) ) ) || ( (&( * ((std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_17 ( LvalueRef::bind(&raw const ( * lhs_ ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) == (&( * ((std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_17 ( LvalueRef::bind(&raw const ( * rhs_ ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) )   ) ;
}
pub unsafe fn operator_ne_9(
    lhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    rhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> bool {
    let lhs_ =  lhs_.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    let rhs_ =  rhs_.as_ptr() as *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    return !({
        let _lhs_: *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  = lhs_ ;
        operator_eq_8(LvalueRef::bind(_lhs_), LvalueRef::bind(rhs_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental___propagate_const_conversion_c_std_unique_ptr_S__std_default_delete_S____S__false_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental___propagate_const_conversion_nc_std_unique_ptr_S__std_default_delete_S____S__false_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___ { pub __base : EmptyBase< std_experimental___propagate_const_conversion_c_std_unique_ptr_S__std_default_delete_S____S__false_ > , pub __base_1 : EmptyBase< std_experimental___propagate_const_conversion_nc_std_unique_ptr_S__std_default_delete_S____S__false_ > , __empty: EmptyObject, }
impl std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        u_: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) {
        let u_ = u_.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        std_unique_ptr_S__std_default_delete_S__::constructor_6(
            &raw mut (*this)._M_t,
            RvalueRef::bind(u_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental_propagate_const_std_unique_ptr_S_____is_propagate_const_std_unique_ptr_S__std_default_delete_S___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    pub __base: EmptyBase<
        std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___,
    >,
    _M_t: std_unique_ptr_S__std_default_delete_S__,
}
impl std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_S__std_default_delete_S__::construct_1(&raw mut (*this)._M_t);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        p_: RvalueRef<std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___>,
    ) {
        let p_ = p_.as_ptr()
            as *mut std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___;
        std_unique_ptr_S__std_default_delete_S__::constructor_6(
            &raw mut (*this)._M_t,
            RvalueRef::bind(&mut (*p_)._M_t),
        );
    }
    pub unsafe fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> *const S {
        let this = this.as_ptr()
            as *const std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___;
        return std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::get_19(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get_19(this: LvalueRef<Const<Self>>) -> *const S {
        let this = this.as_ptr()
            as *const std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___;
        return std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::__to_raw_pointer_4_class_std_unique_ptr_struct_S_ ( LvalueRef ::bind ( & ( * this ) . _M_t ) , ) ;
    }
    pub unsafe fn operator_arrow_20(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr()
            as *mut std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___;
        return std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::get_22(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn get_22(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr()
            as *mut std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___;
        return std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::__to_raw_pointer_2_class_std_unique_ptr_struct_S_ ( LvalueRef ::bind ( & mut ( * this ) . _M_t ) , ) ;
    }
    unsafe fn __to_raw_pointer_2_class_std_unique_ptr_struct_S_(
        u_: LvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) -> *mut S {
        let u_ = u_.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        return std_unique_ptr_S__std_default_delete_S__::get(LvalueRef::bind(&raw const (*u_)));
    }
    unsafe fn __to_raw_pointer_4_class_std_unique_ptr_struct_S_(
        u_: LvalueRef<Const<std_unique_ptr_S__std_default_delete_S__>>,
    ) -> *const S {
        let u_ = u_.as_ptr() as *const std_unique_ptr_S__std_default_delete_S__;
        return (std_unique_ptr_S__std_default_delete_S__::get(LvalueRef::bind(&raw const (*u_))))
            .cast_const();
    }
}
impl std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    pub unsafe fn constructor_2_1(this: *mut Self, f_: RvalueRef<FnPtr<fn()>>) {
        let f_ = f_.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this)._M_exit_function).write((*f_).move_from());
        (&raw mut (*this)._M_execute_on_destruction).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    _M_exit_function: FnPtr<fn()>,
    _M_execute_on_destruction: bool,
}
impl std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {}
impl Destructible for std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__;
        if (*this)._M_execute_on_destruction {
            (*this)._M_exit_function.call();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_S_ {
    __empty: EmptyObject,
}
impl std_default_delete_S_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut S) {
        let this = this.as_ptr() as *const std_default_delete_S_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<S>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut S,
        _a1: LvalueRef<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    pub pointer_: *mut S,
}
impl std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut S) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut S) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_;
        let mut deleter: std_default_delete_S_ = <std_default_delete_S_>::default();
        std_default_delete_S_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut S) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_;
        let mut old: *mut S = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_S_ptr_struct_std_default_delete_struct_S__1(
        this: LvalueRef<Self>,
        mut p: *mut S,
        _a1: LvalueRef<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>,
    ) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_;
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_;
        std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>::default());
    }
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut S) {
        std___unique_ptr_data_S_ptr__std_default_delete_S___true_::constructor_2(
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
pub struct std_unique_ptr_S__std_default_delete_S__ {
    data_: std___unique_ptr_data_S_ptr__std_default_delete_S___true_,
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        std___unique_ptr_data_S_ptr__std_default_delete_S___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_S__std_default_delete_S__::release(LvalueRef::bind(&raw mut (*other))),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut S {
        let this = this.as_ptr() as *const std_unique_ptr_S__std_default_delete_S__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut S {
        let this = this.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        let mut p: *mut S = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_S__std_default_delete_S__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut S = (*this).data_.pointer_;
                std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_S__std_default_delete_S__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) -> LvalueRef<std_unique_ptr_S__std_default_delete_S__> {
        let this = this.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        let other = other.as_ptr() as *mut std_unique_ptr_S__std_default_delete_S__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut S = std_unique_ptr_S__std_default_delete_S__::release(LvalueRef::bind(
                &raw mut (*other),
            ));
            let _arg1: *mut std___unique_ptr_data_S_ptr__std_default_delete_S___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__assign_8_struct_S_ptr_struct_std_default_delete_struct_S__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_10(__return: *mut std_unique_ptr_S__std_default_delete_S__) {
    std_unique_ptr_S__std_default_delete_S__::constructor_3_2(
        __return,
        Box::leak(Box::<S>::new(<S>::default())) as *mut S,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S {
    pub n: i32,
}
impl S {
    pub unsafe fn get_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut S;
        return (*this).n;
    }
    pub unsafe fn get_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const S;
        return -(*this).n;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe { S { n: 3 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1());
    object!(p,  std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  , |p| { temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(p, RvalueRef::bind(temporary!(__tmp_5 = std::slice::from_raw_parts( c"hi" .as_ptr()  , (0..).take_while(|&i| *(c"hi" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ))  });
    {
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_9 = {
                    std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const o ) , )
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_9);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_8,) => {
                    (  * __tmp_8   ).put_str(&string_bytes( &( * ((std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_18 ( LvalueRef::bind(&raw mut p ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                    &raw mut (*__tmp_8)
                }
            } as *mut Stream,)
            {
                (__tmp_7,) => {
                    (  * __tmp_7   ).put(   (  (  * ( std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_16 ( LvalueRef::bind(&raw mut p ) , ) ) .cast_const()   ).len() - 1  ) as u64    );
                    &raw mut (*__tmp_7)
                }
            } as *mut Stream,)
            {
                (__tmp_6,) => {
                    (  * __tmp_6   ).put_str(&string_bytes( &(*temporary!(__tmp_10, std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::value_or_26_const_char__ref_arr5arr ( LvalueRef::bind(&raw const o ) , &raw mut __tmp_10 , & std::mem::transmute(*b"none\0") , ) ) )  ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    assign!(o = p);
    {
        {
            let mut __tmp_11 = {
                {
                    let _lhs_: *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & o ;
                    operator_eq_8(LvalueRef::bind(_lhs_), LvalueRef::bind(&p))
                }
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_11);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_8 ( LvalueRef::bind(&raw mut p ) ,  *std::cell::LazyCell::force_mut(&mut *&raw mut nullopt_7)  , ) ;
    {
        match ({
            let mut __tmp_13 = {
                {
                    let _lhs_: *const std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  = & o ;
                    operator_ne_9(LvalueRef::bind(_lhs_), LvalueRef::bind(&p))
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_13);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_12,) => {
                (  * __tmp_12   ).put( std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(&raw const p ) , )  );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(a, [i32; 3], |a| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = 1);
            temporary!(__tmp_15 = 2);
            temporary!(__tmp_16 = 3);
            make_array_1(
                a,
                RvalueRef::bind(&mut __tmp_14),
                RvalueRef::bind(&mut __tmp_15),
                RvalueRef::bind(&mut __tmp_16),
            )
        }
    });
    {
        match (match (match ({
            (*libcc2rs::cout_unsafe()).put((3) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_19,) => {
                (*__tmp_19).put(a[2_usize]);
                &raw mut (*__tmp_19)
            }
        } as *mut Stream,)
        {
            (__tmp_18,) => {
                (*__tmp_18).put(gcd_2(12, 18));
                &raw mut (*__tmp_18)
            }
        } as *mut Stream,)
        {
            (__tmp_17,) => {
                (*__tmp_17).put(lcm_3(4, 6));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        q,
        std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___,
        |q| {
            temporary!(__tmp_20: std_unique_ptr_S__std_default_delete_S__ = ZeroInitialization::zero_init());
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::constructor_6_1(q, RvalueRef::bind(temporary!(__tmp_20, make_unique_10 ( &raw mut __tmp_20 , ) ) ))
        }
    );
    let cq: *const std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ = &q;
    {
        match ({
            let mut __tmp_22 = {
                S::get_1 ( LvalueRef::bind(&raw mut ( * std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ :: operator_arrow_20 ( LvalueRef::bind(&raw mut q ) , ) ) ) , )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_22);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_21,) => {
                (  * __tmp_21   ).put( S::get_2 ( LvalueRef::bind(&raw const ( * std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ :: operator_arrow_17 ( LvalueRef::bind(&raw const ( * cq ) ) , ) ) ) , )  );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        object!(
            e,
            std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__,
            |e| {
                temporary!(__tmp_23: FnPtr<fn()> = ZeroInitialization::zero_init());
                std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__::constructor_2_1(e, RvalueRef::bind(temporary!(__tmp_23 = FnPtr::<fn()>::new ( | | { unsafe { {( *libcc2rs::cout_unsafe()  ).put_c_str((c"exit\n" .as_ptr() ) as *const libc::c_char);} ;
} } ) ) ))
            }
        );
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"body\n".as_ptr()) as *const libc::c_char);
        };
    }
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___and__std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_nullopt_t____std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_in_place_t____std___not__std_is_reference_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___and__std_is_copy_constructible_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_is_convertible_const_char__ref_arr5arr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const in_place_4);
    std::cell::LazyCell::force(&*&raw const nullopt_7);
}
