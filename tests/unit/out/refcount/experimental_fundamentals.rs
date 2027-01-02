extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn make_array_1(
    __return: Ptr<Box<[i32]>>,
    t__0: RvalueRef<i32>,
    t__1: RvalueRef<i32>,
    t__2: RvalueRef<i32>,
) {
    let t__0 = t__0.as_pointer();
    let t__1 = t__1.as_pointer();
    let t__2 = t__2.as_pointer();
    __return.write(Box::<[i32]>::from([t__0.read(), t__1.read(), t__2.read()]));
    return;
}
pub fn gcd_2(mut m: i32, mut n: i32) -> i32 {
    const _: () = assert!(true, "is_integral<M>::value && is_integral<N>::value");;
    const _: () = assert!(
        true,
        "!is_same<remove_cv_t<M>, bool>::value &&\n                    !is_same<remove_cv_t<N>, bool>::value"
    );;
    let mut a: i32 = if m < 0 { -(m as i32) } else { m as i32 };
    let mut b: i32 = if n < 0 { -(n as i32) } else { n as i32 };
    'loop_: while b != 0 {
        let mut rest: i32 = a % b;
        a = b;
        b = rest;
    }
    return a;
}
pub fn lcm_3(mut m: i32, mut n: i32) -> i32 {
    if (m == 0) || (n == 0) {
        return 0;
    }
    let mut product: i32 = ((m as i32) / ({ gcd_2(m, n) })) * n;
    return if product < 0 { -product } else { product };
}
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_2_1(this: Ptr<Self>, t_: RvalueRef<Vec<i8>>) {
        let t_ = t_.as_pointer();
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(field_ptr!(this, __base), in_place_4 .with(|rc| *rc.borrow()) , RvalueRef::bind((t_ ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_1(field_ptr!(this, __base)) ;
    }    pub fn operator_assign_8 ( this: LvalueRef<Self> , mut _a0 : std_experimental_nullopt_t , ) -> LvalueRef<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this = this.as_pointer();
        {
            std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return  (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer()   ;
    }
    pub fn operator_deref_17(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).const_cast() ) ;
    }
    pub fn operator_deref_18(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_is_engaged ( LvalueRef::bind(field_ptr!(this , __base) ) , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_5(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: RvalueRef<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_6(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn value_or_26_const_char__ref_arr5arr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        u_: Ptr<i8>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(
            true,
            "__and_<is_copy_constructible<_Tp>,\n\t\t\t       is_convertible<_Up&&, _Tp>>()"
        );;
        if {
            std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_is_engaged ( LvalueRef::bind(field_ptr!(this , __base) ) , )
        } {
            __return .write ( (  *(  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).const_cast().upgrade().deref()    ).clone() ) ;
            return;
        } else {
            __return.write({
                let mut __bytes = (u_).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental_in_place_t {}
thread_local!(
    pub static in_place_4: Value<std_experimental_in_place_t> =
        Rc::new(RefCell::new(<std_experimental_in_place_t>::default()));
);
pub type std_experimental_nullopt_t__Construct = i32;
pub const std_experimental_nullopt_t__Construct__Token: std_experimental_nullopt_t__Construct = 0;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_experimental_nullopt_t {}
impl std_experimental_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: std_experimental_nullopt_t__Construct) {}
}
thread_local!(
    pub static nullopt_7: Value<std_experimental_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_experimental_nullopt_t> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_experimental_nullopt_t::constructor_1(
            __v.as_pointer(),
            std_experimental_nullopt_t__Construct__Token,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, mut _a0: std_experimental_in_place_t , args_: RvalueRef<Vec<i8> >, ) { let args_ = args_.as_pointer(); field!(this, anon_5).write({ let __u: Value<anon_5> = Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init())); anon_5::_M_payload(__u.as_pointer()).write( args_.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, _M_engaged).write(true ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental__Optional_base_std_basic_string_char____Empty_byte {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub _M_payload: Vec<i8>,
}
impl anon_5 {
    pub fn _M_empty(
        this: Ptr<Self>,
    ) -> Ptr<std_experimental__Optional_base_std_basic_string_char____Empty_byte> {
        this.reinterpret_cast()
    }
    pub fn _M_payload(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, _M_payload)
    }
}
impl Default for anon_5 {
    fn default() -> Self {
        <anon_5 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(32)]
    anon_5: anon_5,
    #[offset(32)]
    _M_engaged: bool,
}
impl std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_5).write({ let __u: Value<anon_5> = Rc::new(RefCell::new(<anon_5 as ZeroInitialization>::zero_init())); anon_5::_M_empty(__u.as_pointer()).write( <std_experimental__Optional_base_std_basic_string_char____Empty_byte >::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, _M_engaged).write(false ); } pub  fn constructor_5(this: Ptr<Self>, other_: LvalueRef<Const<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>, ) { let other_ = other_.const_cast(); field!(this, anon_5).write(<anon_5 >::default() ); field!(this, _M_engaged).write(false ); if field!(other_, _M_engaged).read() {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind((other_ ).clone()) , ) }   ).const_cast() ) , ) }   ;
} } pub  fn constructor_6(this: Ptr<Self>, other_: RvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >, ) { let other_ = other_.as_pointer(); field!(this, anon_5).write(<anon_5 >::default() ); field!(this, _M_engaged).write(false ); if field!(other_, _M_engaged).read() {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind((other_ ).clone()) , ) }   ).as_pointer() ) , ) }   ;
} } fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return field!(this , _M_engaged).read() ;
} fn _M_get_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone() ) ;
} fn _M_get_12 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( (anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone() ) ;
} fn _M_destruct ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , _M_engaged) .write( false ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue((anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone())) ;
} fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , _M_engaged).read() {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_destruct ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn _M_construct_13_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args_: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args_ = args_.const_cast(); { let __p = (( (anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone()  ).to_any() ).reinterpret_cast::<Vec<i8> >(); (__p.clone()).write({ (  *args_.upgrade().deref()    ).clone()  }) ;
__p } ;
field!(this , _M_engaged) .write( true ) ;
} fn _M_construct_13_class_std_basic_string_char_ ( this: LvalueRef<Self> , args_: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let args_ = args_.as_pointer(); { let __p = (( (anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone()  ).to_any() ).reinterpret_cast::<Vec<i8> >(); (__p.clone()).write(args_.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
__p } ;
field!(this , _M_engaged) .write( true ) ;
} }
impl CopyAssignable for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>, ) -> LvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if ( field!(this , _M_engaged).read() ) && ( field!(other_, _M_engaged).read() ) { match ((  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() , (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind((other_ ).clone()) , ) }   ).const_cast() ,) { (tmp_0_, tmp_1_,) => { {tmp_0_ .write(  { ( *tmp_1_.upgrade().deref()  ).clone() }  ) ;
} } } ;
} else { if field!(other_, _M_engaged).read() {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_12 ( LvalueRef::bind((other_ ).clone()) , ) }   ).const_cast() ) , ) }   ;
} else {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(this.clone()) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >, ) -> LvalueRef<std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); if ( field!(this , _M_engaged).read() ) && ( field!(other_, _M_engaged).read() ) { match ((  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() , (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind((other_ ).clone()) , ) }   ).as_pointer() ,) { (tmp_2_, tmp_3_,) => { {tmp_2_ .write( tmp_3_.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } } ;
} else { if field!(other_, _M_engaged).read() {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_construct_13_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_get_11 ( LvalueRef::bind((other_ ).clone()) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::_M_reset ( LvalueRef::bind(this.clone()) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std_experimental__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(this , _M_engaged).read() { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_5::_M_payload(field_ptr!(this , anon_5) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_5)));
} }
impl std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub fn operator_eq_8(
    lhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    rhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> bool {
    let lhs_ = lhs_.const_cast();
    let rhs_ = rhs_.const_cast();
    return (  {   ( { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind((lhs_ ).clone()) , ) } ) as i32    } == {   ( { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind((rhs_ ).clone()) , ) } ) as i32    }  ) && (   ( ! (   { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind((lhs_ ).clone()) , ) }   ) ) || ( (&(*(  { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_17 ( LvalueRef::bind((lhs_ ).clone()) , ) }   ).const_cast().upgrade().deref()) ) == (&(*(  { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_17 ( LvalueRef::bind((rhs_ ).clone()) , ) }   ).const_cast().upgrade().deref()) ) )   ) ;
}
pub fn operator_ne_9(
    lhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    rhs_: LvalueRef<Const<std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
) -> bool {
    let lhs_ = lhs_.const_cast();
    let rhs_ = rhs_.const_cast();
    return !({
        operator_eq_8(
            LvalueRef::bind((lhs_).clone()),
            LvalueRef::bind((rhs_).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental___propagate_const_conversion_c_std_unique_ptr_S__std_default_delete_S____S__false_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental___propagate_const_conversion_nc_std_unique_ptr_S__std_default_delete_S____S__false_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___ { #[offset(0)] #[byte_size(1)] pub __base : std_experimental___propagate_const_conversion_c_std_unique_ptr_S__std_default_delete_S____S__false_ , #[offset(0)] #[byte_size(1)] pub __base_1 : std_experimental___propagate_const_conversion_nc_std_unique_ptr_S__std_default_delete_S____S__false_ , }
impl std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    pub fn constructor_6_1(
        this: Ptr<Self>,
        u_: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) {
        let u_ = u_.as_pointer();
        field!(this, __base).write(<std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___ >::default() );
        std_unique_ptr_S__std_default_delete_S__::constructor_6(
            field_ptr!(this, _M_t),
            RvalueRef::bind((u_).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental_propagate_const_std_unique_ptr_S_____is_propagate_const_std_unique_ptr_S__std_default_delete_S___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___,
    #[offset(0)]
    #[byte_size(8)]
    _M_t: std_unique_ptr_S__std_default_delete_S__,
}
impl std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_experimental___propagate_const_conversions_std_unique_ptr_S__std_default_delete_S___ >::default() );
        std_unique_ptr_S__std_default_delete_S__::construct_1(field_ptr!(this, _M_t));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        p_: RvalueRef<std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___>,
    ) {
        let p_ = p_.as_pointer();
        field!(this, __base).write({ (*p_.upgrade().deref()).__base });
        std_unique_ptr_S__std_default_delete_S__::constructor_6(
            field_ptr!(this, _M_t),
            RvalueRef::bind(field_ptr!(p_, _M_t)),
        );
    }
    pub fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return {
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::get_19(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get_19(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return {
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::__to_raw_pointer_4_class_std_unique_ptr_struct_S_ ( LvalueRef ::bind ( field_ptr!(this , _M_t) ) , )
        };
    }
    pub fn operator_arrow_20(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return {
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::get_22(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get_22(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return {
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::__to_raw_pointer_2_class_std_unique_ptr_struct_S_ ( LvalueRef ::bind ( field_ptr!(this , _M_t) ) , )
        };
    }
    fn __to_raw_pointer_2_class_std_unique_ptr_struct_S_(
        u_: LvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) -> Ptr<S> {
        let u_ = u_.as_pointer();
        return { std_unique_ptr_S__std_default_delete_S__::get(LvalueRef::bind((u_).clone())) };
    }
    fn __to_raw_pointer_4_class_std_unique_ptr_struct_S_(
        u_: LvalueRef<Const<std_unique_ptr_S__std_default_delete_S__>>,
    ) -> Ptr<S> {
        let u_ = u_.const_cast();
        return { std_unique_ptr_S__std_default_delete_S__::get(LvalueRef::bind((u_).clone())) };
    }
}
impl std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    pub fn constructor_2_1(this: Ptr<Self>, f_: RvalueRef<FnPtr<fn()>>) {
        let f_ = f_.as_pointer();
        field!(this, _M_exit_function).write((*f_.upgrade().deref()).move_from());
        field!(this, _M_execute_on_destruction).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(1)]
pub struct std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_exit_function: FnPtr<fn()>,
    #[offset(0)]
    _M_execute_on_destruction: bool,
}
impl std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {}
impl Destructible for std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, _M_execute_on_destruction).read() {
            {
                ({ ((*this.upgrade().deref())._M_exit_function).clone() }).call()
            };
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_S_ {}
impl std_default_delete_S_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<S>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(4usize > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<S>,
        _a1: LvalueRef<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<S>,
}
impl std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<S>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<S>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_S_> =
            Rc::new(RefCell::new(<std_default_delete_S_>::default()));
        std_default_delete_S_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<S>) {
        let this = this.as_pointer();
        let mut old: Ptr<S> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_S_ptr_struct_std_default_delete_struct_S__1(
        this: LvalueRef<Self>,
        mut p: Ptr<S>,
        _a1: LvalueRef<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_ {
                pointer_: Ptr::<S>::null(),
            }
        }
    }
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_S_ptr__std_default_delete_S___true_>::default());
    }
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<S>) {
        std___unique_ptr_data_S_ptr__std_default_delete_S___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_S__std_default_delete_S__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_S_ptr__std_default_delete_S___true_,
}
impl std_unique_ptr_S__std_default_delete_S__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_S_ptr__std_default_delete_S___true_::constructor_4_1(
            field_ptr!(this, data_),
            { std_unique_ptr_S__std_default_delete_S__::release(LvalueRef::bind((other).clone())) },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<S> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        let mut p: Ptr<S> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<S>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_S__std_default_delete_S__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<S>::null());
    }
}
impl MoveAssignable for std_unique_ptr_S__std_default_delete_S__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_S__std_default_delete_S__>,
    ) -> LvalueRef<std_unique_ptr_S__std_default_delete_S__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_S_ptr__std_default_delete_S___true_::__assign_8_struct_S_ptr_struct_std_default_delete_struct_S__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_S__std_default_delete_S__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_10(__return: Ptr<std_unique_ptr_S__std_default_delete_S__>) {
    std_unique_ptr_S__std_default_delete_S__::constructor_3_2(
        __return.clone(),
        Ptr::alloc(<S>::default()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub n: i32,
}
impl S {
    pub fn get_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, n).read();
    }
    pub fn get_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return -field!(this, n).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        { S { n: 3 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1());
    object!(p,  std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___  , |p| { temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2_1(p.clone(), RvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"hi" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) ))  });
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_8 = {
                            {
                                std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(o .as_pointer() ) , )
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                        libcc2rs::cout()
                    },
                    {
                        ( *(  { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_18 ( LvalueRef::bind(p .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                    },
                ) {
                    (__tmp_7, mut __tmp_9) => {
                        __tmp_7.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_9)));
                        (__tmp_7).clone()
                    }
                },
                {
                    (  (  * ( { std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_16 ( LvalueRef::bind(p .as_pointer() ) , ) } ) .upgrade().deref()   ).len() - 1  ) as u64
                },
            ) {
                (__tmp_6, mut __tmp_10) => {
                    __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                    (__tmp_6).clone()
                }
            },
            {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::value_or_26_const_char__ref_arr5arr ( LvalueRef::bind(o .as_pointer() ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"none" ) , )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            },
        ) {
            (__tmp_5, mut __tmp_11) => {
                __tmp_5.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_11)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    assign!(o = p);
    {
        {
            let mut __tmp_12 = {
                {
                    operator_eq_8(
                        LvalueRef::bind(o.as_pointer()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_8 ( LvalueRef::bind(p .as_pointer() ) , nullopt_7 .with(|rc| *rc.borrow()) , ) ;
    {
        match (
            {
                let mut __tmp_14 = {
                    {
                        operator_ne_9(
                            LvalueRef::bind(o.as_pointer()),
                            LvalueRef::bind(p.as_pointer()),
                        )
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                libcc2rs::cout()
            },
            {
                {
                    std_experimental_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::to_bool ( LvalueRef::bind(p .as_pointer() ) , )
                }
            },
        ) {
            (__tmp_13, mut __tmp_15) => {
                __tmp_13.with_mut(|__v: &mut Stream| __v.put(__tmp_15));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(a, Box<[i32]>, |a| {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_16 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_17 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_18 = Rc::new(RefCell::new(3)));
            make_array_1(
                a.clone(),
                RvalueRef::bind(__tmp_16.as_pointer()),
                RvalueRef::bind(__tmp_17.as_pointer()),
                RvalueRef::bind(__tmp_18.as_pointer()),
            )
        }
    });
    {
        match (
            match (
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((3) as u64));
                        libcc2rs::cout()
                    },
                    { { (*a.borrow())[2_usize] } },
                ) {
                    (__tmp_21, mut __tmp_22) => {
                        __tmp_21.with_mut(|__v: &mut Stream| __v.put(__tmp_22));
                        (__tmp_21).clone()
                    }
                },
            ) {
                (__tmp_20,) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put({ gcd_2(12, 18) }));
                    (__tmp_20).clone()
                }
            },
        ) {
            (__tmp_19,) => {
                __tmp_19.with_mut(|__v: &mut Stream| __v.put({ lcm_3(4, 6) }));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        q,
        std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___,
        |q| {
            temporary!(__tmp_23: Value<std_unique_ptr_S__std_default_delete_S__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___::constructor_6_1(q.clone(), RvalueRef::bind(temporary!(__tmp_23,   { make_unique_10 ( __tmp_23.as_pointer() , ) }   ) ))
        }
    );
    let cq: Ptr<std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___> =
        q.as_pointer();
    {
        match (
            {
                let mut __tmp_25 = {
                    {
                        S::get_1(LvalueRef::bind({
                            std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ :: operator_arrow_20 ( LvalueRef::bind(q .as_pointer() ) , )
                        }))
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_25));
                libcc2rs::cout()
            },
            {
                {
                    S::get_2(LvalueRef::bind({
                        std_experimental_propagate_const_std_unique_ptr_S__std_default_delete_S___ :: operator_arrow_17 ( LvalueRef::bind((cq ).clone()) , )
                    }))
                }
            },
        ) {
            (__tmp_24, mut __tmp_26) => {
                __tmp_24.with_mut(|__v: &mut Stream| __v.put(__tmp_26));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        object!(
            e,
            std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__,
            |e| {
                temporary!(__tmp_27: Value<FnPtr<fn()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_experimental_scope_exit__lambda_at_experimental_fundamentals_cpp_34_37__::constructor_2_1(e.clone(), RvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(FnPtr::<fn()>::new ( | | { { {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b"exit\n" ) )));} ;
} } ) ))) ))
            }
        );
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"body\n")))
            });
        };
    }
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___and__std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_nullopt_t____std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_in_place_t____std___not__std_is_reference_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{}
libcc2rs::foreign_struct!(std___and__std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_nullopt_t____std___not__std_is_same_std_basic_string_char__std_char_traits_char___std_allocator_char____std_experimental_in_place_t____std___not__std_is_reference_std_basic_string_char__std_char_traits_char___std_allocator_char_____);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___and__std_is_copy_constructible_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_is_convertible_const_char__ref_arr5arr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
libcc2rs::foreign_struct!(std___and__std_is_copy_constructible_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_is_convertible_const_char__ref_arr5arr__std_basic_string_char__std_char_traits_char___std_allocator_char____);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_4.with(|_| ());
    let _ = nullopt_7.with(|_| ());
}
