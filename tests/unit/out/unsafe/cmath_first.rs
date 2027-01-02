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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    base_: RandomAccessIterator<Num>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Num>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<Num>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<Num>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Num> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        object!(position, RandomAccessIterator<Num>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut Num)),
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut n: i64) -> LvalueRef<Num> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        return LvalueRef::bind({
            temporary!(__tmp_0: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ZeroInitialization::zero_init());
            & mut ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_0 =   std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_add ( LvalueRef::bind(&raw const ( * this ) ) , n , )   ) ) ) ) , ) ).as_ptr() as *mut Num ) )
        });
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ( * this ) .clone() ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return old.clone();
    }    pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_add ( this: LvalueRef<Const<Self>> , mut n : i64 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____{
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
        {
            temporary!(__tmp_1: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = ZeroInitialization::zero_init();
                std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_1, Subtraction::subtraction( &raw mut __tmp_1 , (& ( * this ) . base_ ).bind_lvalue_const(), (&(  n as isize   )).bind_lvalue_const()) )) ) ;
                __v
            };
        };
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type DifferenceType = i64 ; type ValueType = Num ; type Pointer = *mut Num ; type Reference = LvalueRef<Num >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_cmp_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> libcc2rs::StrongOrdering {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    return {
        temporary!(__tmp_4: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_4 , ) );
            temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) );
            __normal_iterator_operator_Spaceship_3(
                LvalueRef::bind(&mut __tmp_4),
                LvalueRef::bind(&mut __tmp_5),
            )
        }
    };
}
pub unsafe fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ >>,
) -> i64 {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  ;
    return ({
        temporary!(__tmp_7: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<Num>  ,  temporary!(__tmp_9, std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_9 , ) ) as *const RandomAccessIterator<Num>  ,) { (__tmp_6, __tmp_8,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_6 ).bind_lvalue_const(), (__tmp_8 ).bind_lvalue_const()); __r} } }
    }) as i64;
}
pub unsafe fn Root_5(mut x: f64) -> f64 {
    return (x).sqrt();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Num {
    pub v: f32,
}
impl Num {
    pub unsafe fn constructor_1(this: *mut Self, mut f: f32) {
        (&raw mut (*this).v).write(f);
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = this.as_ptr() as *const Num;
        let o = o.as_ptr() as *const Num;
        return ((*this).v) < ((*o).v);
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = this.as_ptr() as *const Num;
        let o = o.as_ptr() as *const Num;
        return ((*this).v) == ((*o).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct is_rev___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct is_rev_std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num_____
{
    __empty: EmptyObject,
}
pub unsafe fn test_6(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Num>;
    object!(o, CxxVector<Num>, |o| Constructor::construct(
        o,
        (({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (last).bind_lvalue_const(),
                (first).bind_lvalue_const(),
            );
            __r
        }) as usize,)
    ));
    {
        temporary!(__tmp_10: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ZeroInitialization::zero_init());
        {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(
                    __tmp_10,
                    Constructor::construct(&raw mut __tmp_10, ((first).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_11,
                    Constructor::construct(&raw mut __tmp_11, ((last).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __out = (temporary!(__tmp_12 = vector_rbegin_7(LvalueRef::bind(&mut o),)))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <Num as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct(&raw mut __v, (__out.bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_13,
                Constructor::construct(&raw mut __tmp_13, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_14,
                Addition::addition(
                    &raw mut __tmp_14,
                    (first).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(
                __tmp_15,
                Constructor::construct(&raw mut __tmp_15, ((last).bind_lvalue_const(),))
            );
            partial_sort_8(
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
                ParameterObject::bind(&mut __tmp_15),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, false as i32);
}
pub unsafe fn test_9(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    object!(o, CxxVector<Num>, |o| Constructor::construct(
        o,
        (({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & last ;
            operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&first))
        }) as usize,)
    ));
    {
        temporary!(__tmp_16: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = ZeroInitialization::zero_init());
        {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_16 = first.clone()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_17 = last.clone()))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_18 = vector_rbegin_7(LvalueRef::bind(&mut o),)))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <Num as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct(&raw mut __v, (__out.bind_rvalue(),));
            };
        }
    };
    {
        let _first: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = first .clone() ;
        let _middle: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_add ( LvalueRef::bind(&raw const first ) , 2_i64 , ) ;
        partial_sort_10(_first, _middle, last.clone())
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, true as i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, Root_5(4_f64));
    object!(v, CxxVector<Num>, |v| {
        temporary!(__tmp_19: [ Num ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_19, {
                    Num::constructor_1(&raw mut (*&raw mut __tmp_19)[0], 3_f32);
                    Num::constructor_1(&raw mut (*&raw mut __tmp_19)[1], 1_f32);
                    Num::constructor_1(&raw mut (*&raw mut __tmp_19)[2], 2_f32);
                }) as *const Num,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_20: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_20 = (v).begin());
            temporary!(__tmp_21 = (v).end());
            test_6(
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
            )
        }
    };
    {
        let _first: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = vector_rbegin_7 ( LvalueRef ::bind ( & mut v ) , ) ;
        let _last: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = vector_rend_11 ( LvalueRef ::bind ( & mut v ) , ) ;
        test_9(_first, _last)
    };
    libc::printf(
        c"%g %g %g\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).v as f64,
        (*(v).element(1_usize)).v as f64,
        (*(v).element(2_usize)).v as f64,
    );
    0
}
pub unsafe fn heap_rise_12(
    first: ParameterObject<RandomAccessIterator<Num>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Num>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let value = value.as_ptr() as *mut Num;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(Num::operator_lt(
            LvalueRef::bind(
                &raw const (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr()),
            ),
            LvalueRef::bind(value),
        )) {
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
pub unsafe fn heap_rise_13(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Num>,
) {
    let value = value.as_ptr() as *mut Num;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if ! (   Num :: operator_lt ( LvalueRef::bind(&raw const ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , parent , ) ).as_ptr() as *mut Num ) ) ) , LvalueRef ::bind ( value ) , )   ) { break ;
}
        ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , hole , ) ).as_ptr() as *mut Num ) ) =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , parent , ) ).as_ptr() as *mut Num )   ;
        hole = parent;
    }
    ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , hole , ) ).as_ptr() as *mut Num ) ) =   * value   ;
}
pub unsafe fn heap_adjust_14(
    first: ParameterObject<RandomAccessIterator<Num>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Num>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let value = value.as_ptr() as *mut Num;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _o: *const Num = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            Num::operator_lt(
                LvalueRef::bind(
                    &raw const (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(child as isize)).bind_lvalue_const(),
                    )
                    .as_ptr()),
                ),
                LvalueRef::bind(_o),
            )
        } {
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
        temporary!(__tmp_22: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_22,
                Constructor::construct(&raw mut __tmp_22, ((first).bind_lvalue_const(),))
            );
            heap_rise_12(
                ParameterObject::bind(&mut __tmp_22),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn heap_adjust_15(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Num>,
) {
    let value = value.as_ptr() as *mut Num;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let __object = &raw const ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , child , ) ).as_ptr() as *mut Num ) ) ;
            let _o: *const Num  = & ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) ,   ( child ) - ( 1_i64 )   , ) ).as_ptr() as *mut Num ) ) ;
            Num::operator_lt(LvalueRef::bind(__object), LvalueRef::bind(_o))
        } {
            child.prefix_dec();
        }
        ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , hole , ) ).as_ptr() as *mut Num ) ) =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , child , ) ).as_ptr() as *mut Num )   ;
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , hole , ) ).as_ptr() as *mut Num ) ) =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) ,   ( child ) - ( 1_i64 )   , ) ).as_ptr() as *mut Num )   ;
        hole = (child) - (1_i64);
    }
    heap_rise_13(first.clone(), hole, top, LvalueRef::bind(value));
}
pub unsafe fn pop_heap_16(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Num>;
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
        let mut value: Num = *Subscripting::subscripting(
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
            temporary!(__tmp_23: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_23,
                    Constructor::construct(&raw mut __tmp_23, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_14(
                    ParameterObject::bind(&mut __tmp_23),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn pop_heap_17(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let mut n: i64 = {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & last ;
        operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&first))
    };
    if (n) > (1_i64) {
        let mut value : Num =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) ,   ( n ) - ( 1_i64 )   , ) ).as_ptr() as *mut Num )   ;
        ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) ,   ( n ) - ( 1_i64 )   , ) ).as_ptr() as *mut Num ) ) =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , 0_i64 , ) ).as_ptr() as *mut Num )   ;
        {
            let _hole: i64 = (n) - (n);
            let _n: i64 = (n) - (1_i64);
            heap_adjust_15(first.clone(), _hole, _n, LvalueRef::bind(&mut value))
        };
    }
}
pub unsafe fn make_heap_18(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Num>;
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
            let mut value: Num = *Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(i)).bind_lvalue_const(),
            )
            .as_ptr();
            {
                temporary!(__tmp_24: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_24,
                        Constructor::construct(&raw mut __tmp_24, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_14(
                        ParameterObject::bind(&mut __tmp_24),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn make_heap_19(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    let mut n: i64 = {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & last ;
        operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&first))
    };
    {
        let mut i: i64 = (n) / (2_i64);
        'loop_: while (i) > (0_i64) {
            i.prefix_dec();
            let mut value : Num =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_index ( LvalueRef::bind(&raw const first ) , i , ) ).as_ptr() as *mut Num )   ;
            heap_adjust_15(first.clone(), i, n, LvalueRef::bind(&mut value));
        }
    }
}
pub unsafe fn sort_heap_20(
    first: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Num>;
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
                temporary!(__tmp_25: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
                temporary!(__tmp_26: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_25,
                        Constructor::construct(&raw mut __tmp_25, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_26,
                        Constructor::construct(&raw mut __tmp_26, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_16(
                        ParameterObject::bind(&mut __tmp_25),
                        ParameterObject::bind(&mut __tmp_26),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_21(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    'loop_: while ({
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & last ;
        operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&first))
    }) > (1_i64)
    {
        'for_body: {
            pop_heap_17(first.clone(), last.clone());
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_dec_10 ( LvalueRef::bind(&raw mut last ) , ) ;
    }
}
pub unsafe fn partial_sort_8(
    first: ParameterObject<RandomAccessIterator<Num>>,
    middle: ParameterObject<RandomAccessIterator<Num>>,
    last: ParameterObject<RandomAccessIterator<Num>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Num>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<Num>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Num>;
    {
        temporary!(__tmp_27: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_27,
                Constructor::construct(&raw mut __tmp_27, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_28,
                Constructor::construct(&raw mut __tmp_28, ((middle).bind_lvalue_const(),))
            );
            make_heap_18(
                ParameterObject::bind(&mut __tmp_27),
                ParameterObject::bind(&mut __tmp_28),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<Num>, |it| Constructor::construct(
            it,
            ((middle).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    let _o: *const Num = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut Num));
                    Num::operator_lt(
                        LvalueRef::bind(
                            &raw const (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                .as_ptr() as *mut Num)),
                        ),
                        LvalueRef::bind(_o),
                    )
                } {
                    let mut value: Num = *((Indirection::indirection((&mut it).bind_lvalue_const()))
                        .as_ptr() as *mut Num);
                    (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut Num)) = *((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut Num);
                    {
                        temporary!(__tmp_29: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_29,
                                Constructor::construct(
                                    &raw mut __tmp_29,
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            let _hole: i64 = ({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (middle).bind_lvalue_const(),
                                );
                                __r
                            }) as i64;
                            let _n: i64 = ({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (first).bind_lvalue_const(),
                                );
                                __r
                            }) as i64;
                            heap_adjust_14(
                                ParameterObject::bind(&mut __tmp_29),
                                _hole,
                                _n,
                                LvalueRef::bind(&mut value),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_30: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_30,
                Constructor::construct(&raw mut __tmp_30, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_31,
                Constructor::construct(&raw mut __tmp_31, ((middle).bind_lvalue_const(),))
            );
            sort_heap_20(
                ParameterObject::bind(&mut __tmp_30),
                ParameterObject::bind(&mut __tmp_31),
            )
        }
    };
}
pub unsafe fn partial_sort_10(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut middle : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____,
) {
    make_heap_19(first.clone(), middle.clone());
    {
        let mut it : std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ = middle .clone() ;
        'loop_: while !({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & it ;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            'for_body: {
                if {
                    let __object = &raw const ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *mut Num ) ) ;
                    let _o: *const Num  = & ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Num ) ) ;
                    Num::operator_lt(LvalueRef::bind(__object), LvalueRef::bind(_o))
                } {
                    let mut value : Num =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *mut Num )   ;
                    ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *mut Num ) ) =   * ((std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Num )   ;
                    {
                        let _first: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = first .clone() ;
                        let _hole: i64 = {
                            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & middle ;
                            let _b: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & middle ;
                            operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(_b))
                        };
                        let _n: i64 = {
                            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = & middle ;
                            operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&first))
                        };
                        heap_adjust_15(_first, _hole, _n, LvalueRef::bind(&mut value))
                    };
                }
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    sort_heap_21(first.clone(), middle.clone());
}
pub unsafe fn __normal_iterator_operator_Spaceship_3(
    a: LvalueRef<Const<RandomAccessIterator<Num>>>,
    b: LvalueRef<Const<RandomAccessIterator<Num>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<Num>;
    let b = b.as_ptr() as *const RandomAccessIterator<Num>;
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
pub unsafe fn vector_rbegin_7(
    self_: LvalueRef<CxxVector<Num>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    let self_ = self_.as_ptr() as *mut CxxVector<Num>;
    {
        temporary!(__tmp_32: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_32 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_11(
    self_: LvalueRef<CxxVector<Num>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____
{
    let self_ = self_.as_ptr() as *mut CxxVector<Num>;
    {
        temporary!(__tmp_33: RandomAccessIterator<Num> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_33 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type IndirectionResult = LvalueRef<Num >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Num > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Num ) ) ) } }
impl AssignableFrom<LvalueRef<Self>> for Num {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_ptr() as *mut Self;
        let rhs = rhs.as_ptr() as *mut Self;
        LvalueRef::bind({
            (*lhs) = *rhs;
            lhs
        })
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<()> for Num {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Num::constructor_1(__return, 0_f32);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Num {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Num_ptr__std_vector_Num__std_allocator_Num____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( ! (   { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Num {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
