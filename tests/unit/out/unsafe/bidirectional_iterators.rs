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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____
{
    base_: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
}
impl std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ { pub unsafe fn constructor_2(this: *mut Self, mut base: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ , ) { (&raw mut (*this).base_).write(base .clone() ); } pub unsafe fn base ( this: LvalueRef<Const<Self>> , ) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ { let this =  this.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ; return ( * this ) . base_ .clone() ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<f32 > { let this =  this.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ; let mut position : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ( * this ) . base_ .clone() ;
;
;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut position ) , ) ;
return LvalueRef ::bind ( & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const position . __base ) , ) ).as_ptr() as *mut f32 ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ > { let this =  this.as_ptr() as *mut std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ; Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ > { let this =  this.as_ptr() as *mut std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ; Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ { type DifferenceType = isize ; type ValueType = f32 ; type Pointer = *mut f32 ; type Reference = LvalueRef<f32 >; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
    b: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ;
    return {
        temporary!(__tmp_0: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ZeroInitialization::zero_init());
        {
            let __object = & ( * (temporary!(__tmp_0 = std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) ) . __base ;
            let _o: *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = & ( * (temporary!(__tmp_1 = std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ) ) . __base ;
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(__object) , LvalueRef ::bind ( _o ) , )
        }
    };
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
    b: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  ;
    return {
        temporary!(__tmp_2: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ZeroInitialization::zero_init());
        {
            let __object = & ( * (temporary!(__tmp_2 = std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ) ) . __base ;
            let _o: *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = & ( * (temporary!(__tmp_3 = std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ) ) . __base ;
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(__object) , LvalueRef ::bind ( _o ) , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    i_: RandomAccessIterator<f32>,
}
impl Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).i_).write(RandomAccessIterator::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, i: ParameterObject<RandomAccessIterator<f32>>) {
        let i = i.as_ptr() as *mut RandomAccessIterator<f32>;
        Constructor::construct(&raw mut (*this).i_, ((i).bind_lvalue_const(),));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<f32> {
        let this =  this.as_ptr() as *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&(*this).i_).bind_lvalue_const())).as_ptr()
                as *mut f32)),
        );
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ >>,
    ) -> bool {
        let this =  this.as_ptr() as *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        let o =  o.as_ptr() as *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        return Cpp17EqualityComparable::is_equal(
            (&(*this).i_).bind_lvalue_const(),
            (&(*o).i_).bind_lvalue_const(),
        );
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ >>,
    ) -> bool {
        let this =  this.as_ptr() as *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        let o =  o.as_ptr() as *const Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        return NotEqualComparable::is_not_equal(
            (&(*this).i_).bind_lvalue_const(),
            (&(*o).i_).bind_lvalue_const(),
        );
    }
}
impl IteratorTraits
    for Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type DifferenceType = isize;
    type ValueType = f32;
    type Pointer = *mut f32;
    type Reference = LvalueRef<f32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    pub __base:
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
}
impl Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_2(this: *mut Self, i: ParameterObject<RandomAccessIterator<f32>>) {
        let i = i.as_ptr() as *mut RandomAccessIterator<f32>;
        {
            temporary!(__tmp_4: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_4, Constructor::construct( &raw mut __tmp_4 , ((i ).bind_lvalue_const(),)) )) )
        };
    }
    pub unsafe fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > {
        let this =  this.as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        PrefixIncrement::prefix_increment((&mut (*this).__base.i_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_dec_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > {
        let this =  this.as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).__base.i_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
        let this =  this.as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
        let mut r : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ( * this ) .clone() ;
        {
            let mut __v: RandomAccessIterator<f32> = ZeroInitialization::zero_init();
            PostfixIncrement::postfix_increment(
                &raw mut __v,
                (&mut (*this).__base.i_).bind_lvalue(),
            );
        };
        return r.clone();
    }
}
impl IteratorTraits
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type DifferenceType = isize;
    type ValueType = f32;
    type Pointer = *mut f32;
    type Reference = LvalueRef<f32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<f32>, |v| Constructor::construct(
        v,
        ((&mut (CxxInitializerList::new(
            &mut ([3_f32, 1_f32, 2_f32, 5_f32, 4_f32,]) as *const f32,
            5
        )))
            .bind_parameter_object(),)
    ));
    object!(r, CxxVector<f32>, |r| Constructor::construct(r, (3_usize,)));
    object!(
        e,
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
        |e| {
            temporary!(__tmp_10: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
            if {
                temporary!(__tmp_6: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                temporary!(__tmp_7: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                temporary!(__tmp_8: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                temporary!(__tmp_9: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                temporary!(__tmp_5: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                Cpp17EqualityComparable::is_equal((temporary!(__tmp_5,   { let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_6 = (v ).begin() )) ) ;
__v } ; let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_7 = (v ).end() )) ) ;
__v } ; temporary!(__tmp_8 = (r ).begin() ); temporary!(__tmp_9 = (r ).end() ); partial_sort_copy_2 ( &raw mut __tmp_5 , _first , _last , ParameterObject::bind(& mut __tmp_8) , ParameterObject::bind(& mut __tmp_9) , ) }   )).bind_lvalue_const(), (& mut ((r ).end() )).bind_lvalue_const())
            } {
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(e, ParameterObject::bind(temporary!(__tmp_10 = (v ).end() )) ) ;
            } else {
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_1(e) ;
            }
        }
    );
    libc::printf(
        c"%g %g %g\n".as_ptr() as *const libc::c_char,
        (*(r).element(0_usize)) as f64,
        (*(r).element(1_usize)) as f64,
        (*(r).element(2_usize)) as f64,
    );
    {
        temporary!(__tmp_11: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        reverse_3(
            {
                let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init();
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_11 = (v ).begin() )) ) ;
                __v
            },
            e.clone(),
        )
    };
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)) as f64,
    );
    {
        temporary!(__tmp_12: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_12,
                Addition::addition(
                    &raw mut __tmp_12,
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(__tmp_13 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut f32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const f32;
                let __b = __at(__y) as *const f32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_14: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_14 = (v ).begin() )) ) ;
__v } ;
            let _middle: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_15, Addition::addition( &raw mut __tmp_15 , (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) ) ;
__v } ;
            let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_16 = (v ).end() )) ) ;
__v } ;
            inplace_merge_4(_first, _middle, _last)
        }
    };
    {
        temporary!(__tmp_17: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_17 = (v ).begin() )) ) ;
__v } ;
            let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_18 = (v ).end() )) ) ;
__v } ;
            next_permutation_5(_first, _last)
        }
    };
    let mut c : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = { temporary!(__tmp_19: RandomAccessIterator<f32> = ZeroInitialization::zero_init());temporary!(__tmp_20: RandomAccessIterator<f32> = ZeroInitialization::zero_init());temporary!(__tmp_21: RandomAccessIterator<f32> = ZeroInitialization::zero_init());  { let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_19 = (r ).begin() )) ) ;
__v } ; let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_20 = (r ).end() )) ) ;
__v } ; let _out: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_21 = (v ).end() )) ) ;
__v } ; copy_backward_6 ( _first , _last , _out , ) }   } ;
    libc:: printf ( c"%g %g\n" .as_ptr() as *const libc::c_char ,     ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const c . __base ) , ) ).as_ptr() as *mut f32 ) ) as f64     ,     (  *(v ).element( 4_usize  )  ) as f64     , ) ;
    object!(a,  std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  , |a| { temporary!(__tmp_22: RandomAccessIterator<f32> = ZeroInitialization::zero_init());std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::constructor_2(a, { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_22 = (v ).end() )) ) ;
__v } )  });
    object!(z,  std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  , |z| { temporary!(__tmp_23: RandomAccessIterator<f32> = ZeroInitialization::zero_init());std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::constructor_2(z, { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_23 = (v ).begin() )) ) ;
__v } )  });
    {
        let mut i : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ = a .clone() ;
        'loop_: while {
            let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & i ;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&z))
        } {
            'for_body: {
                libc:: printf ( c"%g " .as_ptr() as *const libc::c_char ,     ( * ((std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *mut f32 ) ) as f64     , ) ;
            }
            std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(&raw mut i ) , ) ;
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & a ;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&z))
        }) as i32,
    );
    {
        temporary!(__tmp_24: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<f32> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_24 = (r).begin());
                temporary!(__tmp_25 = (r).end());
                partial_sort_copy_7(
                    &raw mut __v,
                    a.clone(),
                    z.clone(),
                    ParameterObject::bind(&mut __tmp_24),
                    ParameterObject::bind(&mut __tmp_25),
                )
            };
        }
    };
    reverse_8(a.clone(), z.clone());
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (*(r).element(0_usize)) as f64,
        (*(v).element(0_usize)) as f64,
    );
    {
        temporary!(__tmp_26: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_26 = (v).begin());
            temporary!(__tmp_27 = (v).end());
            stable_sort_9(
                ParameterObject::bind(&mut __tmp_26),
                ParameterObject::bind(&mut __tmp_27),
            )
        }
    };
    {
        temporary!(__tmp_29: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ZeroInitialization::zero_init());
        libc:: printf ( c"%g\n" .as_ptr() as *const libc::c_char ,     ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = prev_10 ( { let mut __v: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = ZeroInitialization::zero_init(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_29 = (v ).end() )) ) ;
__v } , 1_isize , ) ) ) ) . __base ) , ) ).as_ptr() as *mut f32 ) ) as f64     , )
    };
    0
}
pub unsafe fn advance_by_11(
    it: LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    >,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it =  it.as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut ( * it ) ) , ) ;
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut ( * it ) ) , ) ;
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_12(
    it: LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    >,
    mut n: i64,
) {
    let it =  it.as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  ;
    advance_by_11(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_13(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { 'for_body: { n .prefix_inc() ;
} Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut first ) , ) ;
}
    return n;
}
pub unsafe fn distance_14(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> isize {
    return distance_between_13(first.clone(), last.clone(), InputIteratorTag);
}
pub unsafe fn prev_10(
    mut it: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut n: isize,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    advance_12(LvalueRef::bind(&mut it), -n as i64);
    return it.clone();
}
pub unsafe fn copy_backward_6(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut out: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const ( * ((Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ ) ) . __base ) , ) ).as_ptr() as *mut f32 ) ) =   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const ( * ((Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut last ) , ) ).as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ ) ) . __base ) , ) ).as_ptr() as *mut f32 )   ;
}
    return out.clone();
}
pub unsafe fn iter_swap_15(
    mut a: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut b: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    swap(( (Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const a . __base ) , ) ).as_ptr() as *mut f32   ).bind_lvalue(), ( (Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const b . __base ) , ) ).as_ptr() as *mut f32   ).bind_lvalue()) ;
}
pub unsafe fn iter_swap_16(
    mut a : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    mut b : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
) {
    swap(( (std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const a ) , ) ).as_ptr() as *mut f32   ).bind_lvalue(), ( (std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const b ) , ) ).as_ptr() as *mut f32   ).bind_lvalue()) ;
}
pub unsafe fn reverse_3(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut last ) , ) ;
if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { ;
return ;
;
} iter_swap_15 ( first .clone() , last .clone() , ) ;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut first ) , ) ;
}
}
pub unsafe fn reverse_8(
    mut first : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    mut last : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
) {
    'loop_: while {
        let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & first ;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_dec_10 ( LvalueRef::bind(&raw mut last ) , ) ;
        if {
            let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & first ;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        iter_swap_16(first.clone(), last.clone());
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
}
pub unsafe fn rotate_17(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & middle . __base ) , ) { return last .clone() ;
}
    if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const middle . __base ) , LvalueRef ::bind ( & last . __base ) , ) { return first .clone() ;
}
    let mut write : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = first .clone() ;
    let mut next_read : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = first .clone() ;
    {
        let mut read : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = middle .clone() ;
        'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const read . __base ) , LvalueRef ::bind ( & last . __base ) , ) { 'for_body: { if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const write . __base ) , LvalueRef ::bind ( & next_read . __base ) , ) { CopyAssignable::copy_assign((& mut next_read ).bind_lvalue(), (& mut read ).bind_lvalue_const()).as_ptr() ;
} iter_swap_15 ( write .clone() , read .clone() , ) ;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut write ) , ) ;
} Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut read ) , ) ;
}
    }
    let result : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = write .clone() ;
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const write . __base ) , LvalueRef ::bind ( & next_read . __base ) , ) { let next_middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = next_read .clone() ;
;
;
CopyAssignable::copy_assign((& mut next_read ).bind_lvalue(), (& mut write ).bind_lvalue_const()).as_ptr() ;
{ let mut read : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = next_middle .clone() ;
;
;
'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const read . __base ) , LvalueRef ::bind ( & last . __base ) , ) { 'for_body: { if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const write . __base ) , LvalueRef ::bind ( & next_read . __base ) , ) { CopyAssignable::copy_assign((& mut next_read ).bind_lvalue(), (& mut read ).bind_lvalue_const()).as_ptr() ;
} iter_swap_15 ( write .clone() , read .clone() , ) ;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut write ) , ) ;
} Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut read ) , ) ;
} } }
    return result.clone();
}
pub unsafe fn merge_ranges_18(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let comp = comp.as_ptr() as *mut cpp2rust_library_LessElements;
    if ((n1) == (0_i64)) || ((n2) == (0_i64)) {
        return;
    }
    if ((n1) + (n2)) == (2_i64) {
        if {
            let __object = &raw mut (*comp);
            let _a: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const middle . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
            let _b: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const first . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
            cpp2rust_library_LessElements::operator_call_1_float_float(
                LvalueRef::bind(__object),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            iter_swap_15(first.clone(), middle.clone());
        };
        return;
    }
    let mut cut1 : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = first .clone() ;
    let mut cut2 : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = middle .clone() ;
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if (n1) > (n2) {
        half1 = (n1) / (2_i64);
        advance_12(LvalueRef::bind(&mut cut1), half1);
        {
            let mut n: i64 = n2;
            'loop_: while (n) > (0_i64) {
                let mut it : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = cut2 .clone() ;
                advance_12(LvalueRef::bind(&mut it), (n) / (2_i64));
                if {
                    let __object = &raw mut (*comp);
                    let _a: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const it . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
                    let _b: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const cut1 . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
                    cpp2rust_library_LessElements::operator_call_1_float_float(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    half2 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign((& mut cut2 ).bind_lvalue(), ( (Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut it ) , ) ).as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____   ).bind_lvalue_const()).as_ptr() ;
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = (n2) / (2_i64);
        advance_12(LvalueRef::bind(&mut cut2), half2);
        {
            let mut n: i64 = n1;
            'loop_: while (n) > (0_i64) {
                let mut it : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = cut1 .clone() ;
                advance_12(LvalueRef::bind(&mut it), (n) / (2_i64));
                if !({
                    let __object = &raw mut (*comp);
                    let _a: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const cut2 . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
                    let _b: *mut f32  = & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const it . __base ) , ) ).as_ptr() as *mut f32 ) ) ;
                    cpp2rust_library_LessElements::operator_call_1_float_float(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    half1 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign((& mut cut1 ).bind_lvalue(), ( (Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut it ) , ) ).as_ptr() as *mut Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____   ).bind_lvalue_const()).as_ptr() ;
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    let mut next : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = rotate_17 ( cut1 .clone() , middle .clone() , cut2 .clone() , ) ;
    merge_ranges_18(
        first.clone(),
        cut1.clone(),
        next.clone(),
        half1,
        half2,
        LvalueRef::bind(comp),
    );
    merge_ranges_18(
        next.clone(),
        cut2.clone(),
        last.clone(),
        (n1) - (half1),
        (n2) - (half2),
        LvalueRef::bind(comp),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_LessElements {
    __empty: EmptyObject,
}
impl cpp2rust_library_LessElements {
    pub unsafe fn operator_call_1_float_float(
        this: LvalueRef<Self>,
        a: LvalueRef<f32>,
        b: LvalueRef<f32>,
    ) -> bool {
        let this = this.as_ptr() as *mut cpp2rust_library_LessElements;
        let a = a.as_ptr() as *mut f32;
        let b = b.as_ptr() as *mut f32;
        return (*a) < (*b);
    }
}
pub unsafe fn inplace_merge_4(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    let mut comp: cpp2rust_library_LessElements = <cpp2rust_library_LessElements>::default();
    {
        let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = first .clone() ;
        let _middle: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = middle .clone() ;
        let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = last .clone() ;
        let _n1: i64 = distance_14(first.clone(), middle.clone()) as i64;
        let _n2: i64 = distance_14(middle.clone(), last.clone()) as i64;
        merge_ranges_18(_first, _middle, _last, _n1, _n2, LvalueRef::bind(&mut comp))
    };
}
pub unsafe fn heap_rise_19(
    first: ParameterObject<RandomAccessIterator<f32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<f32>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let value = value.as_ptr() as *mut f32;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*value))
        {
            break;
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = parent;
    }
    (*Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr()) = *value;
}
pub unsafe fn heap_adjust_20(
    first: ParameterObject<RandomAccessIterator<f32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<f32>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let value = value.as_ptr() as *mut f32;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr())
        {
            child.prefix_dec();
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_30: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_30,
                Constructor::construct(&raw mut __tmp_30, ((first).bind_lvalue_const(),))
            );
            heap_rise_19(
                ParameterObject::bind(&mut __tmp_30),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn pop_heap_21(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<f32>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        let mut value: f32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_31: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_31,
                    Constructor::construct(&raw mut __tmp_31, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_20(
                    ParameterObject::bind(&mut __tmp_31),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn make_heap_22(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<f32>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = (n) / (2_isize);
        'loop_: while (i) > (0_isize) {
            i.prefix_dec();
            let mut value: f32 = *Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(i)).bind_lvalue_const(),
            )
            .as_ptr();
            {
                temporary!(__tmp_32: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_32,
                        Constructor::construct(&raw mut __tmp_32, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_20(
                        ParameterObject::bind(&mut __tmp_32),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn sort_heap_23(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<f32>;
    'loop_: while ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_33: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                temporary!(__tmp_34: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_33,
                        Constructor::construct(&raw mut __tmp_33, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_34,
                        Constructor::construct(&raw mut __tmp_34, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_21(
                        ParameterObject::bind(&mut __tmp_33),
                        ParameterObject::bind(&mut __tmp_34),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn stable_sort_9(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<f32>;
    {
        temporary!(__tmp_35: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_35,
                Constructor::construct(&raw mut __tmp_35, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_36,
                Constructor::construct(&raw mut __tmp_36, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut f32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const f32;
                let __b = __at(__y) as *const f32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
}
pub unsafe fn partial_sort_copy_2(
    __return: *mut RandomAccessIterator<f32>,
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    out: ParameterObject<RandomAccessIterator<f32>>,
    out_last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<f32>;
    let out_last = out_last.as_ptr() as *mut RandomAccessIterator<f32>;
    object!(middle, RandomAccessIterator<f32>, |middle| {
        Constructor::construct(middle, ((out).bind_lvalue_const(),))
    });
    'loop_: while ( Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) ) && ( NotEqualComparable::is_not_equal((& mut middle ).bind_lvalue_const(), (out_last ).bind_lvalue_const()) ) { 'for_body: { ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut f32 ) ) =   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const first . __base ) , ) ).as_ptr() as *mut f32 )   ;
PrefixIncrement::prefix_increment((& mut middle ).bind_lvalue()).as_ptr() ;
} Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut first ) , ) ;
}
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_37: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_37,
                Constructor::construct(&raw mut __tmp_37, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_38,
                Constructor::construct(&raw mut __tmp_38, ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_22(
                ParameterObject::bind(&mut __tmp_37),
                ParameterObject::bind(&mut __tmp_38),
            )
        }
    };
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { 'for_body: { if   (   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const first . __base ) , ) ).as_ptr() as *mut f32 )   ) < (   * ((Indirection::indirection((out ).bind_lvalue_const())).as_ptr() as *mut f32 )   )   { let mut value : f32 =   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const first . __base ) , ) ).as_ptr() as *mut f32 )   ;
;
;
{ temporary!(__tmp_39: RandomAccessIterator<f32> = ZeroInitialization::zero_init());  { temporary!(__tmp_39, Constructor::construct( &raw mut __tmp_39 , ((out ).bind_lvalue_const(),)) ); let _hole: i64  =   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& mut middle ).bind_lvalue_const(), (& mut middle ).bind_lvalue_const()); __r} ) as i64   ; let _n: i64  =   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& mut middle ).bind_lvalue_const(), (out ).bind_lvalue_const()); __r} ) as i64   ; heap_adjust_20 ( ParameterObject::bind(& mut __tmp_39) , _hole , _n , LvalueRef ::bind ( & mut value ) , ) }   } ;
} } Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(&raw mut first ) , ) ;
}
    {
        temporary!(__tmp_40: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_40,
                Constructor::construct(&raw mut __tmp_40, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_41,
                Constructor::construct(&raw mut __tmp_41, ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_23(
                ParameterObject::bind(&mut __tmp_40),
                ParameterObject::bind(&mut __tmp_41),
            )
        }
    };
    Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sort_copy_7(
    __return: *mut RandomAccessIterator<f32>,
    mut first : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    mut last : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    out: ParameterObject<RandomAccessIterator<f32>>,
    out_last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<f32>;
    let out_last = out_last.as_ptr() as *mut RandomAccessIterator<f32>;
    object!(middle, RandomAccessIterator<f32>, |middle| {
        Constructor::construct(middle, ((out).bind_lvalue_const(),))
    });
    'loop_: while ({
        let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & first ;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) && (NotEqualComparable::is_not_equal(
        (&mut middle).bind_lvalue_const(),
        (out_last).bind_lvalue_const(),
    )) {
        'for_body: {
            ( * ((Indirection::indirection((& mut middle ).bind_lvalue_const())).as_ptr() as *mut f32 ) ) =   * ((std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut f32 )   ;
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
        }
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_42: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_42,
                Constructor::construct(&raw mut __tmp_42, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_43,
                Constructor::construct(&raw mut __tmp_43, ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_22(
                ParameterObject::bind(&mut __tmp_42),
                ParameterObject::bind(&mut __tmp_43),
            )
        }
    };
    'loop_: while {
        let _a: *const std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  = & first ;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            if   (   * ((std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut f32 )   ) < (   * ((Indirection::indirection((out ).bind_lvalue_const())).as_ptr() as *mut f32 )   )   { let mut value : f32 =   * ((std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut f32 )   ;
;
;
{ temporary!(__tmp_44: RandomAccessIterator<f32> = ZeroInitialization::zero_init());  { temporary!(__tmp_44, Constructor::construct( &raw mut __tmp_44 , ((out ).bind_lvalue_const(),)) ); let _hole: i64  =   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& mut middle ).bind_lvalue_const(), (& mut middle ).bind_lvalue_const()); __r} ) as i64   ; let _n: i64  =   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& mut middle ).bind_lvalue_const(), (out ).bind_lvalue_const()); __r} ) as i64   ; heap_adjust_20 ( ParameterObject::bind(& mut __tmp_44) , _hole , _n , LvalueRef ::bind ( & mut value ) , ) }   } ;
}
        }
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    {
        temporary!(__tmp_45: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<f32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_46,
                Constructor::construct(&raw mut __tmp_46, ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_23(
                ParameterObject::bind(&mut __tmp_45),
                ParameterObject::bind(&mut __tmp_46),
            )
        }
    };
    Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn next_permutation_5(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> bool {
    if Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(&raw const first . __base ) , LvalueRef ::bind ( & last . __base ) , ) { return false ;
}
    let mut i : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = last .clone() ;
    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut i ) , ) ;
    'loop_: while Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(&raw const i . __base ) , LvalueRef ::bind ( & first . __base ) , ) { let mut next : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = i .clone() ;
;
;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut i ) , ) ;
if   (   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const i . __base ) , ) ).as_ptr() as *mut f32 )   ) < (   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const next . __base ) , ) ).as_ptr() as *mut f32 )   )   { let mut j : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = last .clone() ;
;
;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut j ) , ) ;
'loop_: while ! (     (   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const i . __base ) , ) ).as_ptr() as *mut f32 )   ) < (   * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const j . __base ) , ) ).as_ptr() as *mut f32 )   )     ) { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(&raw mut j ) , ) ;
} iter_swap_15 ( i .clone() , j .clone() , ) ;
reverse_3 ( next .clone() , last .clone() , ) ;
return true ;
} }
    reverse_3(first.clone(), last.clone());
    return false;
}
pub unsafe fn allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<f32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f32>;
    return <CxxAllocator<f32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_25(_a0: LvalueRef<Const<CxxAllocator<f32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f32>() as u64) as usize;
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: *mut f32,
    args: LvalueRef<Const<f32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
    let args = args.as_ptr() as *const f32;
    {
        let __p: *mut f32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_27(_a0: LvalueRef<CxxAllocator<f32>>, mut object: *mut f32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
    {
        let __p: *mut f32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f32);
        __p
    };
}
pub unsafe fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: *mut f32,
    args: RvalueRef<f32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
    let args = args.as_ptr() as *mut f32;
    {
        let __p: *mut f32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_29(_a0: LvalueRef<CxxAllocator<f32>>, mut object: *mut f32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
}
impl Swappable
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type IndirectionResult = LvalueRef<f32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<f32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef ::bind ( & mut ( * ((Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ).as_ptr() as *mut f32 ) ) )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_4(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_6(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
