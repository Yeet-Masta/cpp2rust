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
    CxxVector::push_back((&mut v).bind_lvalue(), 1);
    CxxVector::push_back((&mut v).bind_lvalue(), 2);
    CxxVector::push_back((&mut v).bind_lvalue(), 3);
    let mut square: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut e1: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            {
                let mut __begin2: RandomAccessIterator<i32> = (v).begin();
                let mut __end2: RandomAccessIterator<i32> = (v).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut e2: i32 =
                        *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                            as *mut i32);
                    square += (e1) * (e2);
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> = (v).begin();
                let mut __end2: RandomAccessIterator<i32> = (v).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *const i32 = &(*((Indirection::indirection(
                        (&mut __begin2).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut i32));
                    square += (*e1) * (*e2);
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *const i32 = &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> = (v).begin();
                let mut __end2: RandomAccessIterator<i32> = (v).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += (*e1) * (*e2);
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> = (v).begin();
                let mut __end2: RandomAccessIterator<i32> = (v).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += (*e1) * (*e2);
                }
            }
        }
    }
    object!(m, CxxVector<CxxVector<i32>>, |m| Constructor::construct(
        m,
        ()
    ));
    object!(v1, CxxVector<i32>, |v1| Constructor::construct(v1, ()));
    CxxVector::push_back((&mut m).bind_lvalue(), (&mut v1).bind_rvalue());
    object!(v2, CxxVector<i32>, |v2| Constructor::construct(v2, ()));
    CxxVector::push_back((&mut m).bind_lvalue(), (&mut v2).bind_rvalue());
    object!(v3, CxxVector<i32>, |v3| Constructor::construct(v3, ()));
    CxxVector::push_back((&mut m).bind_lvalue(), (&mut v3).bind_rvalue());
    {
        let mut __begin1: RandomAccessIterator<CxxVector<i32>> = (m).begin();
        let mut __end1: RandomAccessIterator<CxxVector<i32>> = (m).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let row: *mut CxxVector<i32> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32>));
            {
                let mut __begin2: RandomAccessIterator<i32> = (*row).begin();
                let mut __end2: RandomAccessIterator<i32> = (*row).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let col: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += *col;
                }
            }
        }
    }
    assert!((square) == (144));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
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
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_7(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn __cpp2rust_init_globals() {}
