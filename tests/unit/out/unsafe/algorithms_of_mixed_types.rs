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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    container_: *mut CxxVector<Vec<libc::c_char>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container =  container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_rvalue()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub unsafe fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
        v,
        (3_usize,)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = (v).begin());
            temporary!(__tmp_1 = (v).end());
            fill_1(
                ParameterObject::bind(&mut __tmp_0),
                ParameterObject::bind(&mut __tmp_1),
                &std::mem::transmute(*b"ab\0"),
            )
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*(v).element(2_usize))));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(d, CxxVector<f64>, |d| Constructor::construct(d, (2_usize,)));
    {
        temporary!(__tmp_2: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = (d).begin());
            temporary!(__tmp_3 = (d).end());
            temporary!(__tmp_4 = 1);
            fill_2(
                ParameterObject::bind(&mut __tmp_2),
                ParameterObject::bind(&mut __tmp_3),
                LvalueRef::bind(&mut __tmp_4),
            )
        }
    };
    {
        {
            let mut __tmp_5 = { *(d).element(1_usize) };
            (*libcc2rs::cout_unsafe()).put(__tmp_5);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = (v).begin());
            temporary!(__tmp_7 = (v).end());
            temporary!(
                __tmp_8 = std::slice::from_raw_parts(
                    c"ab".as_ptr(),
                    (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            temporary!(
                __tmp_9 = std::slice::from_raw_parts(
                    c"q".as_ptr(),
                    (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            replace_3(
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
                LvalueRef::bind(&mut __tmp_8),
                LvalueRef::bind(&mut __tmp_9),
            )
        }
    };
    {
        temporary!(__tmp_10: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_10 = (v).begin());
                fill_n_4(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_10),
                    1,
                    &std::mem::transmute(*b"z\0"),
                )
            };
        }
    };
    {
        match ({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*(v).element(0_usize))));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_11,) => {
                (*__tmp_11).put_str(&string_bytes(&(*(v).element(1_usize))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(a, CxxVector<i32>, |a| Constructor::construct(
        a,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    object!(b, CxxVector<i64>, |b| Constructor::construct(b, (3_usize,)));
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_12 = (a).begin());
                temporary!(__tmp_13 = (a).end());
                temporary!(__tmp_14 = (b).begin());
                copy_5(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_12),
                    ParameterObject::bind(&mut __tmp_13),
                    ParameterObject::bind(&mut __tmp_14),
                )
            };
        }
    };
    object!(s, CxxVector<Vec<libc::c_char>>, |s| Constructor::construct(
        s,
        ()
    ));
    let mut w: [*const libc::c_char; 2] = [c"x".as_ptr(), c"yy".as_ptr()];
    {
        let _first: *mut *const libc::c_char = w.as_mut_ptr();
        let _last: *mut *const libc::c_char = w.as_mut_ptr().offset((2) as isize);
        copy_6(_first, _last, back_inserter_0(LvalueRef::bind(&mut s)))
    };
    CxxVector::assign_iterators(
        (&mut s).bind_lvalue(),
        (&mut (w.as_mut_ptr())).bind_parameter_object(),
        (&mut (w.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
    );
    {
        match (match ({
            let mut __tmp_17 = { *(b).element(2_usize) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_17);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_16,) => {
                (*__tmp_16).put_str(&string_bytes(&(*(s).element(1_usize))));
                &raw mut (*__tmp_16)
            }
        } as *mut Stream,)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(((s).size()) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match (match (match ({
                let mut __tmp_21 = {
                    {
                        temporary!(__tmp_22 = (s).begin());
                        temporary!(__tmp_23 = (s).end());
                        binary_search_7(
                            ParameterObject::bind(&mut __tmp_22),
                            ParameterObject::bind(&mut __tmp_23),
                            &std::mem::transmute(*b"x\0"),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_21);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_20,) => {
                    (*__tmp_20).put(
                        (match (
                            temporary!(__tmp_25, {
                                temporary!(__tmp_26 = (s).begin());
                                temporary!(__tmp_27 = (s).end());
                                lower_bound_8(
                                    &raw mut __tmp_25,
                                    ParameterObject::bind(&mut __tmp_26),
                                    ParameterObject::bind(&mut __tmp_27),
                                    &std::mem::transmute(*b"y\0"),
                                )
                            })
                                as *const RandomAccessIterator<Vec<libc::c_char>>,
                            temporary!(__tmp_29 = (s).begin())
                                as *const RandomAccessIterator<Vec<libc::c_char>>,
                        ) {
                            (__tmp_24, __tmp_28) => {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_24).bind_lvalue_const(),
                                    (__tmp_28).bind_lvalue_const(),
                                );
                                __r
                            }
                        }) as i64,
                    );
                    &raw mut (*__tmp_20)
                }
            } as *mut Stream,)
            {
                (__tmp_19,) => {
                    (*__tmp_19).put({
                        temporary!(__tmp_30 = (a).begin());
                        temporary!(__tmp_31 = (a).end());
                        temporary!(__tmp_32 = (b).begin());
                        equal_9(
                            ParameterObject::bind(&mut __tmp_30),
                            ParameterObject::bind(&mut __tmp_31),
                            ParameterObject::bind(&mut __tmp_32),
                        )
                    });
                    &raw mut (*__tmp_19)
                }
            } as *mut Stream,)
            {
                (__tmp_18,) => {
                    (*__tmp_18).put(
                        (match (
                            temporary!(__tmp_34, {
                                temporary!(__tmp_35 = (s).begin());
                                temporary!(__tmp_36 = (s).end());
                                remove_10(
                                    &raw mut __tmp_34,
                                    ParameterObject::bind(&mut __tmp_35),
                                    ParameterObject::bind(&mut __tmp_36),
                                    &std::mem::transmute(*b"x\0"),
                                )
                            })
                                as *const RandomAccessIterator<Vec<libc::c_char>>,
                            temporary!(__tmp_38 = (s).begin())
                                as *const RandomAccessIterator<Vec<libc::c_char>>,
                        ) {
                            (__tmp_33, __tmp_37) => {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_33).bind_lvalue_const(),
                                    (__tmp_37).bind_lvalue_const(),
                                );
                                __r
                            }
                        }) as i64,
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn advance_by_11(
    it: LvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_12(it: LvalueRef<RandomAccessIterator<Vec<libc::c_char>>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    advance_by_11(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_13(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_14(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_39: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_39,
                Constructor::construct(&raw mut __tmp_39, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_40,
                Constructor::construct(&raw mut __tmp_40, ((last).bind_lvalue_const(),))
            );
            distance_between_13(
                ParameterObject::bind(&mut __tmp_39),
                ParameterObject::bind(&mut __tmp_40),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn equal_9(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i64>>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i64>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
                as i64)
                == (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i64)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return true;
}
pub unsafe fn copy_5(
    __return: *mut RandomAccessIterator<i64>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i64>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let out = out.as_ptr() as *mut RandomAccessIterator<i64>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i64)) =
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                    as i64;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}pub unsafe fn copy_6 ( mut first : *mut *const libc::c_char , mut last : *mut *const libc::c_char , mut out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    'loop_: while (first) != (last) {
        'for_body: {
            {
                temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_41 = {
                            let mut __tmp_42 = { *first };
                            std::slice::from_raw_parts(
                                __tmp_42,
                                (0..).take_while(|&i| *(__tmp_42).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , RvalueRef ::bind ( & mut __tmp_41 ) , )
                }
            };
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        first.prefix_inc();
    }
    return out;
}
pub unsafe fn replace_3(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    old_value: LvalueRef<Const<Vec<libc::c_char>>>,
    new_value: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let old_value = old_value.as_ptr() as *const Vec<libc::c_char>;
    let new_value = new_value.as_ptr() as *const Vec<libc::c_char>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (&(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)))
                == (&(*old_value))
            {
                match (
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_43,) => {
                        (*__tmp_43) = (*new_value).clone();
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn fill_1(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 3],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            match (
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                { (*value).as_ptr() },
            ) {
                (__tmp_44, mut __tmp_45) => {
                    let mut __s =
                        ::std::slice::from_raw_parts(__tmp_45, libc::strlen(__tmp_45)).to_vec();
                    __s.push(0);
                    (*__tmp_44) = __s;
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn fill_2(
    first: ParameterObject<RandomAccessIterator<f64>>,
    last: ParameterObject<RandomAccessIterator<f64>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<f64>;
    let last = last.as_ptr() as *mut RandomAccessIterator<f64>;
    let value = value.as_ptr() as *const i32;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut f64)) =
                (*value) as f64;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn fill_n_4(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut n: i32,
    value: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        let mut i: i64 = n as i64;
        'loop_: while (i) > (0_i64) {
            'for_body: {
                match (
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                    { (*value).as_ptr() },
                ) {
                    (__tmp_46, mut __tmp_47) => {
                        let mut __s =
                            ::std::slice::from_raw_parts(__tmp_47, libc::strlen(__tmp_47)).to_vec();
                        __s.push(0);
                        (*__tmp_46) = __s;
                    }
                };
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
            i.prefix_dec();
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn remove_10(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(match (
        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *const Vec<libc::c_char>,
        { (*value).as_ptr() },
    ) {
        (__tmp_48, mut __tmp_49) => {
            (*__tmp_48) == {
                std::slice::from_raw_parts(
                    __tmp_49,
                    (0..).take_while(|&i| *(__tmp_49).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }
    })) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<Vec<libc::c_char>>, |out| {
        Constructor::construct(out, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(match (
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
                { (*value).as_ptr() },
            ) {
                (__tmp_50, mut __tmp_51) => {
                    (*__tmp_50) == {
                        std::slice::from_raw_parts(
                            __tmp_51,
                            (0..).take_while(|&i| *(__tmp_51).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                }
            }) {
                match (
                    ((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_52, __tmp_53) => {
                        (*__tmp_52) = std::mem::replace(&mut (*__tmp_53), vec![0]);
                    }
                };
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_8(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut n: isize = {
        temporary!(__tmp_54: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_54,
                Constructor::construct(&raw mut __tmp_54, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_55,
                Constructor::construct(&raw mut __tmp_55, ((last).bind_lvalue_const(),))
            );
            distance_14(
                ParameterObject::bind(&mut __tmp_54),
                ParameterObject::bind(&mut __tmp_55),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(middle, RandomAccessIterator<Vec<libc::c_char>>, |middle| {
            Constructor::construct(middle, ((first).bind_lvalue_const(),))
        });
        advance_12(LvalueRef::bind(&mut middle), half as i64);
        if basic_string_operator_Less_15(
            LvalueRef::bind(
                &(*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>)),
            ),
            (*value).as_ptr(),
        ) {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn binary_search_7(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
        temporary!(__tmp_56: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_56,
                Constructor::construct(&raw mut __tmp_56, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_57,
                Constructor::construct(&raw mut __tmp_57, ((last).bind_lvalue_const(),))
            );
            lower_bound_8(
                it,
                ParameterObject::bind(&mut __tmp_56),
                ParameterObject::bind(&mut __tmp_57),
                value,
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(basic_string_operator_Less_16(
        (*value).as_ptr(),
        LvalueRef::bind(
            &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)),
        ),
    )));
}
pub unsafe fn allocator_allocate_17(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_18(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_19(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_20(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_21(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_23(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_24(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<*const libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut *const libc::c_char;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write({
            let mut __tmp_58 = { *args };
            std::slice::from_raw_parts(
                __tmp_58,
                (0..).take_while(|&i| *(__tmp_58).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        __p
    };
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(vec![0]);
        __p
    };
}
pub unsafe fn allocator_construct_28(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f64);
        __p
    };
}
pub unsafe fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_30(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i64);
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_32(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_33(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_34(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn basic_string_operator_Less_15(
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    mut b: *const libc::c_char,
) -> bool {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    return ((*a).compare_chars(&::std::slice::from_raw_parts(b, libc::strlen(b)).to_vec()) as i32)
        < (0);
}
pub unsafe fn basic_string_operator_Less_16(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        < ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
