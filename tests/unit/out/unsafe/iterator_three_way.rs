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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = *const i32 ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<i32>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_int_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_int_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_reverse_iterator_int_ptr_;
        return (*this).base_;
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_cmp_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_2 , ) );
            temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_3 , ) );
            __normal_iterator_operator_Spaceship_3(
                LvalueRef::bind(&mut __tmp_2),
                LvalueRef::bind(&mut __tmp_3),
            )
        }
    };
}
pub unsafe fn operator_cmp_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_4 , ) );
            temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) );
            __normal_iterator_operator_Spaceship_5(
                LvalueRef::bind(&mut __tmp_4),
                LvalueRef::bind(&mut __tmp_5),
            )
        }
    };
}
pub unsafe fn operator_cmp_6(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_reverse_iterator_int_ptr_;
    let b = b.as_ptr() as *const std_reverse_iterator_int_ptr_;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*b)))),
        &(std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*a)))),
    ));
}
pub unsafe fn Root_7(mut x: f64) -> f64 {
    return (x).sqrt();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, Root_7(4_f64));
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    let mut a: RandomAccessIterator<i32> = (v).begin();
    let mut b: RandomAccessIterator<i32> = (v).end();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (libcc2rs::is_lt(__normal_iterator_operator_Spaceship_3(
            LvalueRef::bind(&a),
            LvalueRef::bind(&b),
        ))) as i32,
    );
    {
        temporary!(__tmp_6: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::is_lt({
                temporary!(__tmp_6 = vector_rbegin_8(LvalueRef::bind(&mut v),));
                temporary!(__tmp_7 = vector_rend_9(LvalueRef::bind(&mut v),));
                operator_cmp_2(LvalueRef::bind(&mut __tmp_6), LvalueRef::bind(&mut __tmp_7))
            })) as i32,
        )
    };
    object!(c, RandomAccessIterator<i32>, |c| Constructor::construct(
        c,
        ((&mut a).bind_lvalue_const(),)
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (libcc2rs::is_lt(__normal_iterator_operator_Spaceship_10(
            LvalueRef::bind(&c),
            LvalueRef::bind(&b),
        ))) as i32,
    );
    {
        temporary!(__tmp_8: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::is_lt({
                temporary!(__tmp_8 = vector_crbegin_11(LvalueRef::bind(&v),));
                temporary!(__tmp_9 = vector_rend_9(LvalueRef::bind(&mut v),));
                operator_cmp_4(LvalueRef::bind(&mut __tmp_8), LvalueRef::bind(&mut __tmp_9))
            })) as i32,
        )
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"ab".as_ptr(),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_10: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::is_lt({
                temporary!(__tmp_10 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                temporary!(
                    __tmp_11 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                );
                __normal_iterator_operator_Spaceship_12(
                    LvalueRef::bind(&mut __tmp_10),
                    LvalueRef::bind(&mut __tmp_11),
                )
            })) as i32,
        )
    };
    {
        temporary!(__tmp_13: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = match ( temporary!(__tmp_13 = vector_rbegin_8 ( LvalueRef ::bind ( & mut v ) , ) ) as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ,  temporary!(__tmp_15 = vector_rend_9 ( LvalueRef ::bind ( & mut v ) , ) ) as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ,) { (__tmp_12, __tmp_14,) => { {let __a: *const _ =  __tmp_12  ; let __b: *const _ =  __tmp_14  ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { __b } else { __a }} } } ;
                temporary!(__tmp_16 = vector_rend_9(LvalueRef::bind(&mut v),));
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_16))
            }) as i32,
        )
    };
    let mut p: *mut i32 = (v).data();
    {
        temporary!(__tmp_17: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::is_lt({
                temporary!(
                    __tmp_17,
                    std_reverse_iterator_int_ptr_::constructor_2(
                        &raw mut __tmp_17,
                        p.offset((3) as isize)
                    )
                );
                temporary!(
                    __tmp_18,
                    std_reverse_iterator_int_ptr_::constructor_2(&raw mut __tmp_18, p)
                );
                operator_cmp_6(
                    LvalueRef::bind(&mut __tmp_17),
                    LvalueRef::bind(&mut __tmp_18),
                )
            })) as i32,
        )
    };
    0
}
pub unsafe fn __normal_iterator_operator_Spaceship_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn __normal_iterator_operator_Spaceship_12(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn __normal_iterator_operator_Spaceship_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(__normal_iterator_operator_Minus_13(LvalueRef::bind(a), LvalueRef::bind(b)) as i64),
        &(0_i64),
    ));
}
pub unsafe fn __normal_iterator_operator_Spaceship_10(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(__normal_iterator_operator_Minus_14(LvalueRef::bind(a), LvalueRef::bind(b)) as i64),
        &(0_i64),
    ));
}
pub unsafe fn __normal_iterator_operator_Minus_13(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_21,
                Constructor::construct(&raw mut __tmp_21, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_20,
                Constructor::construct(&raw mut __tmp_20, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_19,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_19).bind_lvalue_const(),
                        (&mut __tmp_21).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_14(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_24,
                Constructor::construct(&raw mut __tmp_24, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_23,
                Constructor::construct(&raw mut __tmp_23, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_22,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_24).bind_lvalue_const(),
                        (__tmp_22).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn vector_rbegin_8(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_25 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}pub unsafe fn vector_crbegin_11 ( self_: LvalueRef<Const<CxxVector<i32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
    let self_ = self_.as_ptr() as *const CxxVector<i32>;
    {
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_26 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_9(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_27 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( libcc2rs::is_lt(   { let _a: *const Self  = a ; operator_cmp_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }    ) ) ;
} }
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
