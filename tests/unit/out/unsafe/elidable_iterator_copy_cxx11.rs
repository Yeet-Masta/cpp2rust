#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| Constructor::construct(v, ()));
    CxxVector::push_back((&mut v).bind_lvalue(), 4);
    CxxVector::push_back((&mut v).bind_lvalue(), 7);
    object!(it, RandomAccessIterator<i32>, |it| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match (temporary!(__tmp_1 = 7) as *const i32,) {
            (__tmp_0,) => {
                let __it = (temporary!(__tmp_2 = (v).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_3 = (v).end()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_0)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct(it, (__it.bind_rvalue(),));
            }
        }
    });
    assert!(NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut ((v).end())).bind_lvalue_const()
    ));
    assert!(
        (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)) == (7)
    );
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = (v).begin());
            temporary!(__tmp_5 = (v).end());
            random_shuffle_0(
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
            )
        }
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_6 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_7 = (v).end()))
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
    assert!(((*(v).element(0_usize)) == (4)) && ((*(v).element(1_usize)) == (7)));
    return 0;
}
pub unsafe fn iter_swap_1(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<i32>;
    let b = b.as_ptr() as *mut RandomAccessIterator<i32>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
    );
}
pub unsafe fn random_shuffle_0(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    {
        object!(it, RandomAccessIterator<i32>, |it| Addition::addition(
            it,
            (first).bind_lvalue_const(),
            (&(1_isize)).bind_lvalue_const()
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                object!(
                    other,
                    RandomAccessIterator<i32>,
                    |other| Addition::addition(
                        other,
                        (first).bind_lvalue_const(),
                        (&(((libcc2rs::c_rand()) as isize)
                            % (({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (&mut it).bind_lvalue_const(),
                                    (first).bind_lvalue_const(),
                                );
                                __r
                            }) + (1_isize))))
                            .bind_lvalue_const()
                    )
                );
                if NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (&mut other).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_8,
                                Constructor::construct(
                                    &raw mut __tmp_8,
                                    ((&mut it).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_9,
                                Constructor::construct(
                                    &raw mut __tmp_9,
                                    ((&mut other).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_1(
                                ParameterObject::bind(&mut __tmp_8),
                                ParameterObject::bind(&mut __tmp_9),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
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
pub unsafe fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
