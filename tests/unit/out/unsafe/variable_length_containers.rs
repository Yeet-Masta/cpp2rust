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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Noisy {
    pub v: i32,
}
impl Noisy {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(3);
        {
            (*libcc2rs::cout_unsafe()).put('+' as libc::c_char);
        };
    }
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Noisy;
        {
            (*libcc2rs::cout_unsafe()).put('-' as libc::c_char);
        };
    }
}
pub unsafe fn total_0(mut p: *mut i32, mut n: i32) -> i32 {
    let mut s: i32 = 0_i32;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                s += *p.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 0_i32;
    n = 5;
    let mut __length0: i64 = n as i64;
    let mut __array1: Box<[i32]> = (0..__length0).map(|_| 0_i32).collect::<Box<[i32]>>();
    let mut a: *mut i32 = __array1.as_mut_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                (*a.offset((i) as isize)) = ((i) * (7)) % (5);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_0: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_0 = a)).bind_parameter_object().as_ptr();
            let __last = (temporary!(__tmp_1 = a.offset((n) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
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
        let mut __range1: *mut i32 = a;
        let mut __begin1: *mut i32 = __range1;
        let mut __end1: *mut i32 = __range1.offset(
            (((__length0 as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize))
                .wrapping_div(::std::mem::size_of::<i32>() as usize)) as isize,
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(x);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        {
            let mut __tmp_2 = { total_0(a, n) };
            (*libcc2rs::cout_unsafe()).put(__tmp_2);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut __length2: i64 = n as i64;
    let mut __array3: *mut Vec<libc::c_char> = libcc2rs::leak_array(Box::leak(
        (0..(__length2 as usize))
            .map(|_| vec![0])
            .collect::<Box<[Vec<libc::c_char>]>>(),
    ));
    let _dtor___array3 = {
        let __array3 = __array3.clone();
        ScopeGuard::new(move || unsafe {
            {
                let __p = __array3;
                if !__p.is_null() {
                    let __n = libcc2rs::take_array_length(__p);
                    for __i in (0..__n).rev() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                    }
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
                }
            };
        })
    };
    let mut s: *mut Vec<libc::c_char> = __array3;
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"one".as_ptr(), libc::strlen(c"one".as_ptr())).to_vec();
        __s.push(0);
        (*s.offset((1) as isize)) = __s;
    };
    {
        let __s =
            ::std::slice::from_raw_parts(c"four".as_ptr(), libc::strlen(c"four".as_ptr())).to_vec();
        (*s.offset((4) as isize)).append_chars(&__s);
    };
    {
        let mut __range1: *mut Vec<libc::c_char> = s;
        let mut __begin1: *mut Vec<libc::c_char> = __range1;
        let mut __end1: *mut Vec<libc::c_char> = __range1.offset(
            (((__length2 as usize)
                .wrapping_mul(::std::mem::size_of::<Vec<libc::c_char>>() as usize))
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as usize))
                as isize,
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let t: *mut Vec<libc::c_char> = &mut (*__begin1);
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put('[' as libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*t)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(']' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    {
        let mut __length4: i64 = ((3) + (((n) > (4)) as i32)) as i64;
        let mut __array5: *mut Noisy = libcc2rs::leak_array({
            let __n = (__length4 as usize) as usize;
            let __p: &mut [Noisy] = Box::leak(
                (0..__n)
                    .map(|_| <Noisy>::zero_init())
                    .collect::<Box<[Noisy]>>(),
            );
            for __i in 0..__n {
                Noisy::constructor_1(&raw mut __p[__i]);
            }
            __p
        });
        let _dtor___array5 = {
            let __array5 = __array5.clone();
            ScopeGuard::new(move || unsafe {
                {
                    let __p = __array5;
                    if !__p.is_null() {
                        let __n = libcc2rs::take_array_length(__p);
                        for __i in (0..__n).rev() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                        }
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
                    }
                };
            })
        };
        let mut many: *mut Noisy = __array5;
        {
            (*libcc2rs::cout_unsafe()).put((*many.offset((2) as isize)).v);
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    let mut m: i32 = 3;
    let mut __length6: i64 = n as i64;
    let mut __length7: i64 = m as i64;
    let mut dp: Box<[i64]> = (0..((__length6) * (__length7)))
        .map(|_| 0_i64)
        .collect::<Box<[i64]>>();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j) < (m) {
                        'for_body: {
                            (*(dp.as_mut_ptr().offset(((i as i64) * (__length7)) as isize))
                                .offset((j) as isize)) = if (i != 0) || (j != 0) {
                                (if i != 0 {
                                    *(dp.as_mut_ptr()
                                        .offset(((((i) - (1)) as i64) * (__length7)) as isize))
                                    .offset((j) as isize)
                                } else {
                                    0_i64
                                }) + (if j != 0 {
                                    *(dp.as_mut_ptr().offset(((i as i64) * (__length7)) as isize))
                                        .offset(((j) - (1)) as isize)
                                } else {
                                    0_i64
                                })
                            } else {
                                1_i64
                            };
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(
                        *(dp.as_mut_ptr()
                            .offset(((((n) - (1)) as i64) * (__length7)) as isize))
                        .offset(((m) - (1)) as isize),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(
                    ((((__length6) * (__length7)) as usize)
                        .wrapping_mul(::std::mem::size_of::<i64>() as usize))
                        as u64,
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let mut __range1: *mut i64 = dp.as_mut_ptr();
        let mut __begin1: *mut i64 = __range1;
        let mut __end1: *mut i64 = __range1.offset(
            (((((((__length6) * (__length7)) as usize)
                .wrapping_mul(::std::mem::size_of::<i64>() as usize))
            .wrapping_div((__length7 as usize).wrapping_mul(::std::mem::size_of::<i64>() as usize)))
                as i64)
                * (__length7)) as isize,
        );
        'loop_: while (__begin1) != (__end1) {
            'for_body: {
                let mut row: *mut i64 = __begin1;
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(*row.offset((1) as isize));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
            }
            __begin1 = (__begin1).wrapping_add(__length7 as usize);
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    let mut __length8: i64 = n as i64;
    let mut __array9: *mut CxxVector<i32> = libcc2rs::leak_array(Box::leak(
        (0..(__length8 as usize))
            .map(|_| ZeroInitialization::zero_init())
            .collect::<Box<[CxxVector<i32>]>>(),
    ));
    let _dtor___array9 = {
        let __array9 = __array9.clone();
        ScopeGuard::new(move || unsafe {
            {
                let __p = __array9;
                if !__p.is_null() {
                    let __n = libcc2rs::take_array_length(__p);
                    for __i in (0..__n).rev() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                    }
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
                }
            };
        })
    };
    let mut g: *mut CxxVector<i32> = __array9;
    CxxVector::push_back((g.offset((2) as isize)).bind_lvalue(), 4);
    CxxVector::push_back((g.offset((2) as isize)).bind_lvalue(), 5);
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(((*g.offset((2) as isize)).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(((*g.offset((0) as isize)).size()) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut f: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let a: *mut *mut i32 = &mut a;
            let n: *mut i32 = &mut n;
            let __length0: i64 = __length0;
        },
        |mut i: i32| -> i32 {
            return (*(*a).offset((i) as isize)) + (*n);
        }
    );
    {
        {
            let mut __tmp_4 = { f.call(2) };
            (*libcc2rs::cout_unsafe()).put(__tmp_4);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct(v, ());
            let mut __pos = (*(v)).end();
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_5 = a)).bind_parameter_object(),
                (temporary!(
                    __tmp_6 = a.offset(
                        (((__length0 as usize).wrapping_mul(::std::mem::size_of::<i32>() as usize))
                            .wrapping_div(::std::mem::size_of::<i32>() as usize))
                            as isize
                    )
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut i32 = ZeroInitialization::zero_init());
        {
            match ({
                (*libcc2rs::cout_unsafe()).put(((v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put(*{
                        let mut __v: *mut i32 = ZeroInitialization::zero_init();
                        {
                            let __it = (temporary!(__tmp_8 = a)).bind_parameter_object().as_ptr();
                            let __last = (temporary!(__tmp_9 = a.offset((n) as isize)))
                                .bind_parameter_object()
                                .as_ptr();
                            Constructor::construct(&raw mut __v, (__it.bind_lvalue_const(),));
                            if NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            (&raw mut __v).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            (&raw mut __v).bind_lvalue(),
                                            __it.bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                            }
                        };
                        __v
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut __length10: i64 = ((n) + (1)) as i64;
    let mut seen: Box<[bool]> = (0..__length10).map(|_| false).collect::<Box<[bool]>>();
    {
        temporary!(__tmp_11: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_12: *mut bool = ZeroInitialization::zero_init());
        temporary!(__tmp_13: *mut bool = ZeroInitialization::zero_init());
        match (temporary!(__tmp_11 = false) as *const bool,) {
            (__tmp_10,) => {
                let __it = (temporary!(__tmp_12 = seen.as_mut_ptr()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(
                    __tmp_13 = seen.as_mut_ptr().offset((n) as isize).offset((1) as isize)
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(*__tmp_10)).bind_lvalue_const(),
                    );
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    };
    seen[(n) as usize] = true;
    {
        temporary!(__tmp_15: bool = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_14 = {
                    ({
                        let _first: *mut bool = seen.as_mut_ptr();
                        let _last: *mut bool =
                            seen.as_mut_ptr().offset((n) as isize).offset((1) as isize);
                        temporary!(__tmp_15 = true);
                        count_1(_first, _last, LvalueRef::bind(&mut __tmp_15))
                    }) as i64
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_14);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn count_1(
    mut first: *mut bool,
    mut last: *mut bool,
    value: LvalueRef<Const<bool>>,
) -> isize {
    let value = value.as_ptr() as *const bool;
    let mut n: isize = 0_isize;
    'loop_: while (first) != (last) {
        'for_body: {
            if ((*first) as i32) == ((*value) as i32) {
                n.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return n;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_5(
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
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
