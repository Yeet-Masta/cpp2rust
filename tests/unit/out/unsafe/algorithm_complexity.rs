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
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char____proxy {
    value_: libc::c_char,
    buffer_: *mut Stream,
}
impl std_istreambuf_iterator_char____proxy {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut Stream,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).buffer_)
            .write(BufferPointer::buffer(&(stream as *const Stream).cast_mut()));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return ((*(*this).buffer_).buffer_peek()) as libc::c_char;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        (*(*this).buffer_).buffer_next();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___
{
    c: CxxVector<Vec<libc::c_char>>,
    comp: std_less_std_basic_string_char__,
}
impl std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { Constructor::construct( &raw mut (*this).c , ()) ;
(&raw mut (*this).comp).write(<std_less_std_basic_string_char__ >::default() ); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___  ; return (( * this ) . c ).empty() ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this =  this.as_ptr() as *const std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___  ; return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_0: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { temporary!(__tmp_0 = (( * this ) . c ).begin() ); temporary!(__tmp_1 = (( * this ) . c ).end() ); let _comp: std_less_std_basic_string_char__  = ( * this ) . comp ; push_heap_0 ( ParameterObject::bind(& mut __tmp_0) , ParameterObject::bind(& mut __tmp_1) , _comp , ) }   } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___  ; { temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_3: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { temporary!(__tmp_2 = (( * this ) . c ).begin() ); temporary!(__tmp_3 = (( * this ) . c ).end() ); let _comp: std_less_std_basic_string_char__  = ( * this ) . comp ; pop_heap_1 ( ParameterObject::bind(& mut __tmp_2) , ParameterObject::bind(& mut __tmp_3) , _comp , ) }   } ;
CxxVector::pop_back((& mut ( * this ) . c ).bind_lvalue()) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___  ; Constructor::construct( &raw mut (*this).c , ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub k: i32,
    pub v: i32,
}
pub unsafe fn less_2(a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) -> bool {
    let a = a.as_ptr() as *const P;
    let b = b.as_ptr() as *const P;
    return ((*a).k) < ((*b).k);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<P>, |v| Constructor::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (20) {
            'for_body: {
                CxxVector::push_back(
                    (&mut v).bind_lvalue(),
                    P {
                        k: (((i) * (7)) % (5)),
                        v: i,
                    },
                );
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_4: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = (v).begin());
            temporary!(__tmp_5 = (v).end());
            make_heap_3(
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (v).begin();
        let mut __end1: RandomAccessIterator<P> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*p).k, (*p).v);
        }
    }
    libc::puts(c"".as_ptr());
    {
        temporary!(__tmp_6: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = (v).begin());
            temporary!(__tmp_7 = (v).end());
            pop_heap_4(
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
                Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
            )
        }
    };
    (*(v).back()) = P { k: 2, v: 99 };
    {
        temporary!(__tmp_8: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = (v).begin());
            temporary!(__tmp_9 = (v).end());
            push_heap_5(
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
                Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (v).begin();
        let mut __end1: RandomAccessIterator<P> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*p).k, (*p).v);
        }
    }
    libc::puts(c"".as_ptr());
    {
        temporary!(__tmp_10: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = (v).begin());
            temporary!(__tmp_11 = (v).end());
            sort_heap_6(
                ParameterObject::bind(&mut __tmp_10),
                ParameterObject::bind(&mut __tmp_11),
                Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (v).begin();
        let mut __end1: RandomAccessIterator<P> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*p).k, (*p).v);
        }
    }
    libc::puts(c"".as_ptr());
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (20) {
            'for_body: {
                (*(v).element(i as usize)) = P {
                    k: (((i) * (7)) % (5)),
                    v: i,
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_12: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_12 = (v).begin());
            temporary!(
                __tmp_13,
                Addition::addition(
                    &raw mut __tmp_13,
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(7_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_14 = (v).end());
            partial_sort_7(
                ParameterObject::bind(&mut __tmp_12),
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
                Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (v).begin();
        let mut __end1: RandomAccessIterator<P> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*p).k, (*p).v);
        }
    }
    libc::puts(c"".as_ptr());
    object!(w, CxxVector<P>, |w| Constructor::construct(w, (6_usize,)));
    {
        temporary!(__tmp_15: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<P> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_15 = (v).begin());
                temporary!(__tmp_16 = (v).end());
                temporary!(__tmp_17 = (w).begin());
                temporary!(__tmp_18 = (w).end());
                partial_sort_copy_8(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_15),
                    ParameterObject::bind(&mut __tmp_16),
                    ParameterObject::bind(&mut __tmp_17),
                    ParameterObject::bind(&mut __tmp_18),
                    Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
                )
            };
        }
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (w).begin();
        let mut __end1: RandomAccessIterator<P> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*p).k, (*p).v);
        }
    }
    libc::puts(c"".as_ptr());
    object!(
        mm,
        (RandomAccessIterator<P>, RandomAccessIterator<P>),
        |mm| {
            temporary!(__tmp_19: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_19 = (v).begin());
                temporary!(__tmp_20 = (v).end());
                minmax_element_9(
                    mm,
                    ParameterObject::bind(&mut __tmp_19),
                    ParameterObject::bind(&mut __tmp_20),
                    Some(less_2 as unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool),
                )
            }
        }
    );
    {
        temporary!(__tmp_22: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_22 = (v).begin()) as *const RandomAccessIterator<P>,) {
                (__tmp_21,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut (mm).0).bind_lvalue_const(),
                        (__tmp_21).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
            (match (temporary!(__tmp_24 = (v).begin()) as *const RandomAccessIterator<P>,) {
                (__tmp_23,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut (mm).1).bind_lvalue_const(),
                        (__tmp_23).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    let mut calls: i32 = 0;
    {
        temporary!(__tmp_25: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25 = (v).begin());
            temporary!(__tmp_26 = (v).end());
            is_partitioned_10(
                ParameterObject::bind(&mut __tmp_25),
                ParameterObject::bind(&mut __tmp_26),
                lambda!(
                    {
                        let calls: *mut i32 = &mut calls;
                    },
                    |p: LvalueRef<Const<P>>| -> bool {
                        let p = p.as_ptr() as *const P;
                        (*calls).prefix_inc();
                        return ((*p).k) < (2);
                    }
                ),
            )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, calls);
    object!(b, CxxVector<bool>, |b| Constructor::construct(
        b,
        ((&mut (CxxInitializerList::new(
            &mut ([true, false, true, false, false, true,]) as *const bool,
            6
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_27: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_27 = (b).begin());
            temporary!(__tmp_28 = (b).end());
            make_heap_11(
                ParameterObject::bind(&mut __tmp_27),
                ParameterObject::bind(&mut __tmp_28),
            )
        }
    };
    {
        temporary!(__tmp_29: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_29 = (b).begin());
            temporary!(__tmp_30 = (b).end());
            sort_heap_12(
                ParameterObject::bind(&mut __tmp_29),
                ParameterObject::bind(&mut __tmp_30),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<bool> = (b).begin();
        let mut __end1: RandomAccessIterator<bool> = (b).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: bool =
                *(Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            libc::printf(c"%d".as_ptr() as *const libc::c_char, x as i32);
        }
    }
    libc::puts(c"".as_ptr());
    let mut c: [libc::c_char; 3] = std::mem::transmute(*b"xy\0");
    {
        temporary!(__tmp_31: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_31 = 'z' as libc::c_char);
            fill_n_13(c.as_mut_ptr(), true, LvalueRef::bind(&mut __tmp_31))
        }
    };
    libc::puts((c.as_mut_ptr()).cast_const());
    object!(q, std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::constructor_1());
    {
        temporary!(__tmp_33: [ *const libc::c_char ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_32: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_32 = CxxInitializerList::new(
                temporary!(
                    __tmp_33 = [
                        c"b".as_ptr(),
                        c"d".as_ptr(),
                        c"a".as_ptr(),
                        c"c".as_ptr(),
                        c"e".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                5
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = *__begin1;
            {
                temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_34 = std::slice::from_raw_parts(
                            s,
                            (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::push_18 ( LvalueRef::bind(&raw mut q ) , RvalueRef ::bind ( & mut __tmp_34 ) , )
                }
            };
        }
    }
    'loop_: while ! ( std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::empty ( LvalueRef::bind(&raw const q ) , ) ) { libc:: printf ( c"%s" .as_ptr() as *const libc::c_char ,   (  * ((std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const Vec<libc::c_char> )   ).as_ptr()   , ) ;
std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::pop ( LvalueRef::bind(&raw mut q ) , ) ;
}
    libc::puts(c"".as_ptr());
    libc::printf(
        c"%.10g %.10g\n".as_ptr() as *const libc::c_char,
        hypot_14(2_f64, 3_f64, 6_f64),
        hypot_15(1, 2_f32, 2) as f64,
    );
    let mut ss: Stream = {
        temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_35 = std::slice::from_raw_parts(
                        c"12345 6".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"12345 6".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::OUT) | (Stream::IN),
        )
    };
    let _dtor_ss = DestroyGuard::new(&raw mut ss);
    let mut o: Vec<libc::c_char> = vec!['0' as libc::c_char; (5_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_o = DestroyGuard::new(&raw mut o);
    {
        temporary!(__tmp_36: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            {
                let _first: std_istreambuf_iterator_char__std_char_traits_char__ = {
                    let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut ss),
                    );
                    __v
                };
                temporary!(__tmp_36 = RandomAccessIterator::Vec((o).as_mut_ptr()));
                copy_n_16(
                    &raw mut __v,
                    _first,
                    2,
                    ParameterObject::bind(&mut __tmp_36),
                )
            };
        }
    };
    libc::puts((o).as_ptr());
    {
        temporary!(__tmp_38: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            {
                let _first: std_istreambuf_iterator_char__std_char_traits_char__ = {
                    let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut ss),
                    );
                    __v
                };
                temporary!(
                    __tmp_37,
                    Addition::addition(
                        &raw mut __tmp_37,
                        (temporary!(__tmp_38 = RandomAccessIterator::Vec((o).as_mut_ptr())))
                            .bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                );
                copy_n_16(
                    &raw mut __v,
                    _first,
                    3,
                    ParameterObject::bind(&mut __tmp_37),
                )
            };
        }
    };
    libc::puts((o).as_ptr());
    0
}
pub static mut value_17: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_is_streambuf_iterator_std_istreambuf_iterator_char__std_char_traits_char___
{
    __empty: EmptyObject,
}
pub unsafe fn copy_n_16(
    __return: *mut RandomAccessIterator<libc::c_char>,
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut n: i32,
    out: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let out = out.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let mut count: i64 = n as i64;
    if (count) <= (0_i64) {
        Constructor::construct(__return, ((out).bind_rvalue(),));
        return;
    }
    'loop_: while true {
        (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut libc::c_char)) =
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                &raw const first,
            ));
        PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        if (*count.prefix_dec()) == (0_i64) {
            {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(&raw mut first),
                );
            }
            Constructor::construct(__return, ((out).bind_rvalue(),));
            return;
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn fill_n_13(
    mut first: *mut libc::c_char,
    mut n: bool,
    value: LvalueRef<Const<libc::c_char>>,
) -> *mut libc::c_char {
    let value = value.as_ptr() as *const libc::c_char;
    {
        let mut i: i64 = n as i64;
        'loop_: while (i) > (0_i64) {
            'for_body: {
                (*first) = *value;
                first.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    return first;
}
pub unsafe fn is_partitioned_10(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
    ))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return true;
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
            )) {
                return false;
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return true;
}
pub unsafe fn heap_rise_18(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Vec<libc::c_char>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(std_less_std_basic_string_char__::operator_call(
            LvalueRef::bind(&raw const comp),
            LvalueRef::bind(
                &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr()),
            ),
            LvalueRef::bind(value),
        )) {
            break;
        }
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_39, __tmp_40) => {
                (*__tmp_39) = std::mem::replace(&mut (*__tmp_40), vec![0]);
            }
        };
        hole = parent;
    }
    match (Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr() as *mut Vec<libc::c_char>,)
    {
        (__tmp_41,) => {
            (*__tmp_41) = std::mem::replace(&mut (*value), vec![0]);
        }
    };
}
pub unsafe fn heap_rise_19(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<P>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let value = value.as_ptr() as *mut P;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !((comp).unwrap()(
            LvalueRef::bind(
                &(*Subscripting::subscripting(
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
pub unsafe fn heap_rise_20(
    first: ParameterObject<RandomAccessIterator<bool>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let value = value.as_ptr() as *mut bool;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(((*(Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())) as i32)
            < ((*value) as i32))
        {
            break;
        }
        {
            temporary!(__tmp_43: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_45: *mut bool = ZeroInitialization::zero_init());
            match (
                temporary!(
                    __tmp_43 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(hole as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *mut *mut bool,
                temporary!(
                    __tmp_45 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(parent as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *const *mut bool,
            ) {
                (__tmp_42, __tmp_44) => {
                    *(*__tmp_42) = *(*__tmp_44);
                    *__tmp_42
                }
            }
        };
        hole = parent;
    }
    {
        temporary!(__tmp_47: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(
            __tmp_47 = Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const()
            )
            .as_ptr()
        ) as *mut *mut bool,)
        {
            (__tmp_46,) => {
                *(*__tmp_46) = *value;
                *__tmp_46
            }
        }
    };
}
pub unsafe fn heap_adjust_21(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Vec<libc::c_char>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *mut Vec<libc::c_char>;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *const Vec<libc::c_char> = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const Vec<libc::c_char> = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_less_std_basic_string_char__::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            child.prefix_dec();
        }
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_48, __tmp_49) => {
                (*__tmp_48) = std::mem::replace(&mut (*__tmp_49), vec![0]);
            }
        };
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_50, __tmp_51) => {
                (*__tmp_50) = std::mem::replace(&mut (*__tmp_51), vec![0]);
            }
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_52: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_52,
                Constructor::construct(&raw mut __tmp_52, ((first).bind_lvalue_const(),))
            );
            heap_rise_18(
                ParameterObject::bind(&mut __tmp_52),
                hole,
                top,
                LvalueRef::bind(value),
                comp,
            )
        }
    };
}
pub unsafe fn heap_adjust_22(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<P>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let value = value.as_ptr() as *mut P;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _arg0: *const P = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _arg1: *const P = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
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
        temporary!(__tmp_53: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_53,
                Constructor::construct(&raw mut __tmp_53, ((first).bind_lvalue_const(),))
            );
            heap_rise_19(
                ParameterObject::bind(&mut __tmp_53),
                hole,
                top,
                LvalueRef::bind(value),
                comp,
            )
        }
    };
}
pub unsafe fn heap_adjust_23(
    first: ParameterObject<RandomAccessIterator<bool>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let value = value.as_ptr() as *mut bool;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            temporary!(__tmp_54: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_55: *mut bool = ZeroInitialization::zero_init());
            {
                let _self_: *const *mut bool = temporary!(
                    __tmp_54 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(child as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                );
                temporary!(
                    __tmp_55 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(((child) - (1_i64)) as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                );
                _Bit_reference_operator_Less_24(
                    LvalueRef::bind(_self_),
                    LvalueRef::bind(&mut __tmp_55),
                )
            }
        } {
            child.prefix_dec();
        }
        {
            temporary!(__tmp_57: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_59: *mut bool = ZeroInitialization::zero_init());
            match (
                temporary!(
                    __tmp_57 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(hole as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *mut *mut bool,
                temporary!(
                    __tmp_59 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(child as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *const *mut bool,
            ) {
                (__tmp_56, __tmp_58) => {
                    *(*__tmp_56) = *(*__tmp_58);
                    *__tmp_56
                }
            }
        };
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        {
            temporary!(__tmp_61: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_63: *mut bool = ZeroInitialization::zero_init());
            match (
                temporary!(
                    __tmp_61 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(hole as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *mut *mut bool,
                temporary!(
                    __tmp_63 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(((child) - (1_i64)) as isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *const *mut bool,
            ) {
                (__tmp_60, __tmp_62) => {
                    *(*__tmp_60) = *(*__tmp_62);
                    *__tmp_60
                }
            }
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_64: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_64,
                Constructor::construct(&raw mut __tmp_64, ((first).bind_lvalue_const(),))
            );
            heap_rise_20(
                ParameterObject::bind(&mut __tmp_64),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn push_heap_0(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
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
        let mut value: Vec<libc::c_char> = std::mem::replace(
            &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const(),
            )
            .as_ptr()),
            vec![0],
        );
        let _dtor_value = DestroyGuard::new(&raw mut value);
        {
            temporary!(__tmp_65: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_65,
                    Constructor::construct(&raw mut __tmp_65, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_18(
                    ParameterObject::bind(&mut __tmp_65),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn push_heap_5(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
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
        let mut value: P = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_66: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_66,
                    Constructor::construct(&raw mut __tmp_66, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_19(
                    ParameterObject::bind(&mut __tmp_66),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_1(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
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
        let mut value: Vec<libc::c_char> = std::mem::replace(
            &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const(),
            )
            .as_ptr()),
            vec![0],
        );
        let _dtor_value = DestroyGuard::new(&raw mut value);
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_67, __tmp_68) => {
                (*__tmp_67) = std::mem::replace(&mut (*__tmp_68), vec![0]);
            }
        };
        {
            temporary!(__tmp_69: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_69,
                    Constructor::construct(&raw mut __tmp_69, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_21(
                    ParameterObject::bind(&mut __tmp_69),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_4(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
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
        let mut value: P = *Subscripting::subscripting(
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
            temporary!(__tmp_70: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_70,
                    Constructor::construct(&raw mut __tmp_70, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_22(
                    ParameterObject::bind(&mut __tmp_70),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_25(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let last = last.as_ptr() as *mut RandomAccessIterator<bool>;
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
        let mut value: bool = *(Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr());
        {
            temporary!(__tmp_72: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_74: *mut bool = ZeroInitialization::zero_init());
            match (
                temporary!(
                    __tmp_72 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&((n) - (1_isize))).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *mut *mut bool,
                temporary!(
                    __tmp_74 = Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(0_isize)).bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *const *mut bool,
            ) {
                (__tmp_71, __tmp_73) => {
                    *(*__tmp_71) = *(*__tmp_73);
                    *__tmp_71
                }
            }
        };
        {
            temporary!(__tmp_75: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_75,
                    Constructor::construct(&raw mut __tmp_75, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_23(
                    ParameterObject::bind(&mut __tmp_75),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn make_heap_3(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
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
            let mut value: P = *Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(i)).bind_lvalue_const(),
            )
            .as_ptr();
            {
                temporary!(__tmp_76: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_76,
                        Constructor::construct(&raw mut __tmp_76, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_22(
                        ParameterObject::bind(&mut __tmp_76),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                        comp,
                    )
                }
            };
        }
    }
}
pub unsafe fn make_heap_11(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let last = last.as_ptr() as *mut RandomAccessIterator<bool>;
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
            let mut value: bool = *(Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(i)).bind_lvalue_const(),
            )
            .as_ptr());
            {
                temporary!(__tmp_77: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_77,
                        Constructor::construct(&raw mut __tmp_77, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_23(
                        ParameterObject::bind(&mut __tmp_77),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn sort_heap_6(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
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
                temporary!(__tmp_78: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                temporary!(__tmp_79: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_78,
                        Constructor::construct(&raw mut __tmp_78, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_79,
                        Constructor::construct(&raw mut __tmp_79, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_4(
                        ParameterObject::bind(&mut __tmp_78),
                        ParameterObject::bind(&mut __tmp_79),
                        comp,
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_12(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let last = last.as_ptr() as *mut RandomAccessIterator<bool>;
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
                temporary!(__tmp_80: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
                temporary!(__tmp_81: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_80,
                        Constructor::construct(&raw mut __tmp_80, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_81,
                        Constructor::construct(&raw mut __tmp_81, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_25(
                        ParameterObject::bind(&mut __tmp_80),
                        ParameterObject::bind(&mut __tmp_81),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn partial_sort_7(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
    {
        temporary!(__tmp_82: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_83: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_82,
                Constructor::construct(&raw mut __tmp_82, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_83,
                Constructor::construct(&raw mut __tmp_83, ((middle).bind_lvalue_const(),))
            );
            make_heap_3(
                ParameterObject::bind(&mut __tmp_82),
                ParameterObject::bind(&mut __tmp_83),
                comp,
            )
        }
    };
    {
        object!(it, RandomAccessIterator<P>, |it| Constructor::construct(
            it,
            ((middle).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    let _arg0: *const P =
                        &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                } {
                    let mut value: P = *((Indirection::indirection((&mut it).bind_lvalue_const()))
                        .as_ptr() as *mut P);
                    (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut P)) = *((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut P);
                    {
                        temporary!(__tmp_84: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_84,
                                Constructor::construct(
                                    &raw mut __tmp_84,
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
                            heap_adjust_22(
                                ParameterObject::bind(&mut __tmp_84),
                                _hole,
                                _n,
                                LvalueRef::bind(&mut value),
                                comp,
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_85: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_85,
                Constructor::construct(&raw mut __tmp_85, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_86,
                Constructor::construct(&raw mut __tmp_86, ((middle).bind_lvalue_const(),))
            );
            sort_heap_6(
                ParameterObject::bind(&mut __tmp_85),
                ParameterObject::bind(&mut __tmp_86),
                comp,
            )
        }
    };
}
pub unsafe fn partial_sort_copy_8(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    out: ParameterObject<RandomAccessIterator<P>>,
    out_last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
    let out = out.as_ptr() as *mut RandomAccessIterator<P>;
    let out_last = out_last.as_ptr() as *mut RandomAccessIterator<P>;
    object!(middle, RandomAccessIterator<P>, |middle| {
        Constructor::construct(middle, ((out).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut middle).bind_lvalue_const(),
        (out_last).bind_lvalue_const(),
    )) {
        'for_body: {
            (*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr() as *mut P)) =
                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P);
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_87: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_87,
                Constructor::construct(&raw mut __tmp_87, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_88,
                Constructor::construct(&raw mut __tmp_88, ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_3(
                ParameterObject::bind(&mut __tmp_87),
                ParameterObject::bind(&mut __tmp_88),
                comp,
            )
        }
    };
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                let _arg0: *const P = &(*((Indirection::indirection((first).bind_lvalue_const()))
                    .as_ptr() as *mut P));
                let _arg1: *const P =
                    &(*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut P));
                (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
            } {
                let mut value: P =
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P);
                {
                    temporary!(__tmp_89: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_89,
                            Constructor::construct(&raw mut __tmp_89, ((out).bind_lvalue_const(),))
                        );
                        let _hole: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (&mut middle).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        let _n: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (out).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        heap_adjust_22(
                            ParameterObject::bind(&mut __tmp_89),
                            _hole,
                            _n,
                            LvalueRef::bind(&mut value),
                            comp,
                        )
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    {
        temporary!(__tmp_90: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_90,
                Constructor::construct(&raw mut __tmp_90, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_91,
                Constructor::construct(&raw mut __tmp_91, ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_6(
                ParameterObject::bind(&mut __tmp_90),
                ParameterObject::bind(&mut __tmp_91),
                comp,
            )
        }
    };
    Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn minmax_element_9(
    __return: *mut (RandomAccessIterator<P>, RandomAccessIterator<P>),
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: Option<unsafe fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
    object!(low, RandomAccessIterator<P>, |low| Constructor::construct(
        low,
        ((first).bind_lvalue_const(),)
    ));
    object!(
        high,
        RandomAccessIterator<P>,
        |high| Constructor::construct(high, ((first).bind_lvalue_const(),))
    );
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    if {
        let _arg0: *const P =
            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P));
        let _arg1: *const P =
            &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr() as *mut P));
        (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
    } {
        CopyAssignable::copy_assign((&mut low).bind_lvalue(), (first).bind_lvalue_const()).as_ptr();
    } else {
        CopyAssignable::copy_assign((&mut high).bind_lvalue(), (first).bind_lvalue_const())
            .as_ptr();
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(
                next,
                RandomAccessIterator<P>,
                |next| Constructor::construct(next, ((first).bind_lvalue_const(),))
            );
            PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
            if Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                if {
                    let _arg0: *const P =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                } else if !({
                    let _arg0: *const P =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                break 'loop_;
            }
            if {
                let _arg0: *const P =
                    &(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                        as *mut P));
                let _arg1: *const P = &(*((Indirection::indirection((first).bind_lvalue_const()))
                    .as_ptr() as *mut P));
                (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
            } {
                if {
                    let _arg0: *const P =
                        &(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !({
                    let _arg0: *const P =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            } else {
                if {
                    let _arg0: *const P =
                        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !({
                    let _arg0: *const P =
                        &(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    let _arg1: *const P =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    (comp).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(((low).clone(), (high).clone()));
    return;
}
pub unsafe fn hypot_14(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    let a: f64 = (x).abs();
    let b: f64 = (y).abs();
    let c: f64 = (z).abs();
    let scale: f64 = if (a) < (b) {
        if (b) < (c) { c } else { b }
    } else {
        if (a) < (c) { c } else { a }
    };
    if (scale) == (0_f64) {
        return 0_f64;
    }
    return (scale)
        * ((((((a) / (scale)) * ((a) / (scale))) + (((b) / (scale)) * ((b) / (scale))))
            + (((c) / (scale)) * ((c) / (scale))))
            .sqrt());
}
pub unsafe fn hypot_15(mut x: i32, mut y: f32, mut z: i32) -> f64 {
    return hypot_14(x as f64, y as f64, z as f64);
}
pub unsafe fn allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<P>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut P {
    let self_ = self_.as_ptr() as *mut CxxAllocator<P>;
    return <CxxAllocator<P> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<P>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<P>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<P>() as u64) as usize;
}
pub unsafe fn allocator_max_size_30(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_31(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_32(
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
pub unsafe fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: *mut P,
    args: RvalueRef<P>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
    let args = args.as_ptr() as *mut P;
    {
        let __p: *mut P = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_35(_a0: LvalueRef<CxxAllocator<P>>, mut object: *mut P) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
    {
        let __p: *mut P = (object as *mut ::libc::c_void).cast();
        (__p).write(<P>::default());
        __p
    };
}
pub unsafe fn allocator_construct_36(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_38(_a0: LvalueRef<CxxAllocator<P>>, mut object: *mut P) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
}
pub unsafe fn allocator_destroy_39(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_40(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_operator_EqualEqual_41(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn _Bit_reference_operator_Less_24(
    self_: LvalueRef<Const<*mut bool>>,
    other: LvalueRef<Const<*mut bool>>,
) -> bool {
    let self_ = self_.as_ptr() as *const *mut bool;
    let other = other.as_ptr() as *const *mut bool;
    return (!(*(*self_))) && (*(*other));
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<()> for P {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_17);
}
