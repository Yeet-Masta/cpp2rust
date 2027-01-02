#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_0(l: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let l = l.as_ptr() as *mut CxxInitializerList<i32>;
    let mut s: i32 = 0;
    {
        let mut __begin1: *const i32 = (*l).begin();
        let mut __end1: *const i32 = (*l).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            s += x;
        }
    }
    return s;
}
pub unsafe fn mk_1(__return: *mut CxxVector<i32>) {
    Constructor::construct(
        __return,
        (
            (&mut (CxxInitializerList::new(&mut ([4, 5]) as *const i32, 2)))
                .bind_parameter_object(),
        ),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_1: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_0 = CxxInitializerList::new(temporary!(__tmp_1 = [5, 2, 8,]) as *const i32, 3)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut k: i32 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, k);
        }
    }
    {
        temporary!(__tmp_3: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<Vec<libc::c_char>> = temporary!(
            __tmp_2 = CxxInitializerList::new(
                temporary!(
                    __tmp_3 = [
                        std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                2
            )
        );
        let mut __begin1: *const Vec<libc::c_char> = (*__range1).begin();
        let mut __end1: *const Vec<libc::c_char> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *const Vec<libc::c_char> = &(*__begin1);
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*s).as_ptr());
        }
    }
    {
        temporary!(__tmp_5: [ *const libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_4 = CxxInitializerList::new(
                temporary!(__tmp_5 = [c"x".as_ptr(), c"y".as_ptr(),]) as *const *const libc::c_char,
                2
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = *__begin1;
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, s);
        }
    }
    {
        temporary!(__tmp_6: CxxVector<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<i32> = temporary!(__tmp_6, mk_1(&raw mut __tmp_6,));
        let mut __begin1: RandomAccessIterator<i32> = (*__range1).begin();
        let mut __end1: RandomAccessIterator<i32> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    temporary!(__tmp_7: [ i32 ; 3] = ZeroInitialization::zero_init());
    let mut l: CxxInitializerList<i32> =
        CxxInitializerList::new(temporary!(__tmp_7 = [1, 2, 3,]) as *const i32, 3);
    {
        let mut __begin1: *const i32 = (l).begin();
        let mut __end1: *const i32 = (l).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut i: i32 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, i);
        }
    }
    {
        temporary!(__tmp_9: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_8: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(
                    __tmp_8 =
                        CxxInitializerList::new(temporary!(__tmp_9 = [1, 2,]) as *const i32, 2)
                );
                sum_0(ParameterObject::bind(&mut __tmp_8))
            },
            {
                temporary!(__tmp_10 = l.clone());
                sum_0(ParameterObject::bind(&mut __tmp_10))
            },
        )
    };
    temporary!(__tmp_12: [ i32 ; 2] = ZeroInitialization::zero_init());
    temporary!(__tmp_11: CxxInitializerList<i32> = ZeroInitialization::zero_init());
    let r: *mut CxxInitializerList<i32> = temporary!(
        __tmp_11 = CxxInitializerList::new(temporary!(__tmp_12 = [7, 8,]) as *const i32, 2)
    );
    {
        let mut __begin1: *const i32 = (*r).begin();
        let mut __end1: *const i32 = (*r).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut i: i32 = *__begin1;
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, i);
        }
    }
    temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
    let m: *const i32 = temporary!(__tmp_13 = (3) + (4));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *m);
    0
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
