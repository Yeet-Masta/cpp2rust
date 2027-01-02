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
pub struct P {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn check_0(mut begin: *const libc::c_char, mut limit: *const libc::c_char) {
    let mut limit8: *const libc::c_char = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const libc::c_char = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64,
    );
}
pub unsafe fn check_1(mut begin: *const i32, mut limit: *const i32) {
    let mut limit8: *const i32 = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const i32 = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64,
    );
}
pub unsafe fn check_2(mut begin: *const f64, mut limit: *const f64) {
    let mut limit8: *const f64 = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const f64 = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<f64>().cast_signed()) as i64,
    );
}
pub unsafe fn check_3(mut begin: *const P, mut limit: *const P) {
    let mut limit8: *const P = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const P = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<P>().cast_signed()) as i64,
    );
}
pub unsafe fn check_4(mut begin: *const u8, mut limit: *const u8) {
    let mut limit8: *const u8 = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const u8 = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<u8>().cast_signed()) as i64,
    );
}
pub unsafe fn check_5(mut begin: *const u16, mut limit: *const u16) {
    let mut limit8: *const u16 = limit.offset(-((7) as isize));
    let mut fast: i32 = 0;
    let mut slow: i32 = 0;
    let mut p: *const u16 = begin;
    'loop_: while (p) < (limit8) {
        p = (p).wrapping_add((8 as i32) as usize);
        fast.prefix_inc();
    }
    'loop_: while (p) < (limit) {
        p.prefix_inc();
        slow.prefix_inc();
    }
    libc::printf(
        c"%d %d %d%d%d%d %td\n".as_ptr() as *const libc::c_char,
        fast,
        slow,
        ((begin) >= (limit8)) as i32,
        ((limit8) <= (begin)) as i32,
        ((limit8) > (begin)) as i32,
        ((limit8) == (begin)) as i32,
        ((limit8 as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<u16>().cast_signed()) as i64,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut text: *const libc::c_char = c"abcdef".as_ptr();
    {
        let _begin: *const libc::c_char = text;
        let _limit: *const libc::c_char = text.offset((6) as isize);
        check_0(_begin, _limit)
    };
    let mut a: [i32; 3] = [1, 2, 3];
    {
        let _begin: *const i32 = (a.as_mut_ptr()).cast_const();
        let _limit: *const i32 = (a.as_mut_ptr().offset((3) as isize)).cast_const();
        check_1(_begin, _limit)
    };
    object!(v, CxxVector<f64>, |v| Constructor::construct(v, (5_usize,)));
    {
        let _begin: *const f64 = ((v).data()).cast_const();
        let _limit: *const f64 = ((v).data().offset((5) as isize)).cast_const();
        check_2(_begin, _limit)
    };
    let mut q: [P; 2] = [<P>::default(); 2];
    {
        let _begin: *const P = (q.as_mut_ptr()).cast_const();
        let _limit: *const P = (q.as_mut_ptr().offset((2) as isize)).cast_const();
        check_3(_begin, _limit)
    };
    {
        let _begin: *const i32 = (&raw mut q[(0) as usize].x as *mut i32).cast_const();
        let _limit: *const i32 =
            ((&raw mut q[(0) as usize].x as *mut i32).offset((1) as isize)).cast_const();
        check_1(_begin, _limit)
    };
    let mut h: *mut u8 = Box::leak((0..4_usize).map(|_| 0_u8).collect::<Box<[u8]>>()).as_mut_ptr();
    {
        let _begin: *const u8 = (h).cast_const();
        let _limit: *const u8 = (h.offset((4) as isize)).cast_const();
        check_4(_begin, _limit)
    };
    {
        let _begin: *const u16 = h as *const u16;
        let _limit: *const u16 = h.offset((4) as isize) as *const u16;
        check_5(_begin, _limit)
    };
    {
        let __p = h;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<u8>(),
            )))
        }
    };
    let mut l: *const ::libc::c_void = text.offset(-((2) as isize)) as *const ::libc::c_void;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((l) < (text as *const ::libc::c_void)) as i32,
    );
    0
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f64);
        __p
    };
}
pub unsafe fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn __cpp2rust_init_globals() {}
