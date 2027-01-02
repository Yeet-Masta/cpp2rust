#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(mut x: isize) -> i64 {
    return x as i64;
}
pub unsafe fn g_1(mut x: i64) -> isize {
    return x as isize;
}
pub unsafe fn h_2(a: LvalueRef<Const<*mut i32>>, b: *const [i32; 4]) -> i64 {
    let a = a.as_ptr() as *const *mut i32;
    return (((*a) as usize)
        .wrapping_sub((*b).as_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
}
pub unsafe fn h_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i64 {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return __normal_iterator_operator_Minus_4(LvalueRef::bind(a), LvalueRef::bind(b)) as i64;
}
pub unsafe fn k_5(mut a: *mut i32, mut b: *mut i32) -> i64 {
    return ((b as usize).wrapping_sub(a as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64;
}
pub unsafe fn m_6(v: LvalueRef<CxxVector<i32>>) -> i64 {
    let v = v.as_ptr() as *mut CxxVector<i32>;
    return ({
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match (
            temporary!(__tmp_1 = (*v).end()) as *const RandomAccessIterator<i32>,
            temporary!(__tmp_3 = (*v).begin()) as *const RandomAccessIterator<i32>,
        ) {
            (__tmp_0, __tmp_2) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (__tmp_0).bind_lvalue_const(),
                    (__tmp_2).bind_lvalue_const(),
                );
                __r
            }
        }
    }) as i64;
}
pub unsafe fn n_7(v: LvalueRef<CxxVector<i32>>) -> isize {
    let v = v.as_ptr() as *mut CxxVector<i32>;
    object!(b, RandomAccessIterator<i32>, |b| Constructor::construct(
        b,
        ((&mut ((*v).begin())).bind_lvalue_const(),)
    ));
    return {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = (*v).end());
            __normal_iterator_operator_Minus_4(LvalueRef::bind(&mut __tmp_4), LvalueRef::bind(&b))
        }) as i64
    } as isize;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: [i32; 4] = [0_i32; 4];
    object!(v, CxxVector<i32>, |v| Constructor::construct(v, (3_usize,)));
    object!(b, RandomAccessIterator<i32>, |b| Constructor::construct(
        b,
        ((&mut ((v).begin())).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%ld %td %td %ld %ld %td %td\n".as_ptr() as *const libc::c_char,
            f_0(3_isize),
            g_1(4_i64),
            {
                temporary!(__tmp_5 = x.as_mut_ptr().offset((3) as isize));
                let _b: *const [i32; 4] = &x;
                h_2(LvalueRef::bind(&mut __tmp_5), _b)
            },
            {
                let _a: *mut i32 = x.as_mut_ptr();
                let _b: *mut i32 = x.as_mut_ptr().offset((4) as isize);
                k_5(_a, _b)
            },
            m_6(LvalueRef::bind(&mut v)),
            n_7(LvalueRef::bind(&mut v)),
            {
                temporary!(__tmp_6 = (v).end());
                h_3(LvalueRef::bind(&mut __tmp_6), LvalueRef::bind(&b))
            },
        )
    };
    0
}
pub unsafe fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __normal_iterator_operator_Minus_4(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_9,
                Constructor::construct(&raw mut __tmp_9, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_8,
                Constructor::construct(&raw mut __tmp_8, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_7,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_7).bind_lvalue_const(),
                        (&mut __tmp_9).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __cpp2rust_init_globals() {}
