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
pub struct V {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub uv: [u16; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W {
    pub v: V,
    pub k: [i32; 2],
}
pub unsafe fn sum_0(mut pos: *const f32, mut count: usize, mut stride: usize) -> f32 {
    let mut s: usize = (stride as u64).wrapping_div(::std::mem::size_of::<f32>() as u64) as usize;
    let mut t: f32 = 0_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                t += ((*pos.offset(((i).wrapping_mul(s)) as isize))
                    + ((*pos.offset((((i).wrapping_mul(s)).wrapping_add(1_usize)) as isize))
                        * (2_f32)))
                    + ((*pos.offset((((i).wrapping_mul(s)).wrapping_add(2_usize)) as isize))
                        * (3_f32));
            }
            i.prefix_inc();
        }
    }
    return t;
}
pub unsafe fn scale_1(mut pos: *mut f32, mut count: usize, mut stride: usize) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                let mut p: *mut f32 = pos.offset(
                    ((i as u64).wrapping_mul(
                        (stride as u64).wrapping_div(::std::mem::size_of::<f32>() as u64),
                    )) as isize,
                );
                (*p.offset((0) as isize)) *= 2_f32;
                (*(p.offset((1) as isize))) += 1_f32;
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn total_2(mut points: *const [f32; 3], mut count: i32) -> f32 {
    let mut t: f32 = 0_f32;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (count) {
            'for_body: {
                let mut p: *const f32 = (*points.offset((i) as isize)).as_ptr();
                {
                    let mut axis: i32 = 0;
                    'loop_: while (axis) < (3) {
                        'for_body: {
                            t += *p.offset((axis) as isize);
                        }
                        axis.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut corners: [[[f32; 3]; 3]; 2] = [
        [
            [1_f32, 2_f32, 3_f32],
            [4_f32, 5_f32, 6_f32],
            [7_f32, 8_f32, 9_f32],
        ],
        [
            [1_f32, 1_f32, 1_f32],
            [2_f32, 2_f32, 2_f32],
            [3_f32, 3_f32, 3_f32],
        ],
    ];
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        total_2((corners[(0) as usize].as_mut_ptr()).cast_const(), 6) as f64,
        total_2((corners[(1) as usize].as_mut_ptr()).cast_const(), 3) as f64,
    );
    object!(v, CxxVector<V>, |v| Constructor::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5) {
            'for_body: {
                CxxVector::push_back(
                    (&mut v).bind_lvalue(),
                    V {
                        p: [
                            (i as f32) * (1_f32),
                            (i as f32) * (2_f32),
                            (i as f32) * (3_f32),
                        ],
                        n: [0_f32, 0_f32, 1_f32],
                        uv: [1_u16, 2_u16],
                    },
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        sum_0(
            ((*(v).element(0_usize)).p.as_mut_ptr()).cast_const(),
            5_usize,
            ::std::mem::size_of::<V>(),
        ) as f64,
    );
    scale_1(
        &mut (*(v).element(0_usize)).p[(0) as usize] as *mut f32,
        5_usize,
        ::std::mem::size_of::<V>(),
    );
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        sum_0(
            ((*(v).element(0_usize)).p.as_mut_ptr()).cast_const(),
            5_usize,
            ::std::mem::size_of::<V>(),
        ) as f64,
        (*(v).element(4_usize)).p[(1) as usize] as f64,
    );
    let mut a: [V; 3] = [
        *(v).element(1_usize),
        *(v).element(2_usize),
        *(v).element(3_usize),
    ];
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        sum_0(
            (a[(0) as usize].p.as_mut_ptr()).cast_const(),
            3_usize,
            ::std::mem::size_of::<V>(),
        ) as f64,
    );
    scale_1(
        a[(0) as usize].p.as_mut_ptr(),
        3_usize,
        ::std::mem::size_of::<V>(),
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        a[(2) as usize].p[(0) as usize] as f64,
    );
    let mut w: [W; 2] = [
        W {
            v: (*(v).element(1_usize)),
            k: [1, 2],
        },
        W {
            v: (*(v).element(2_usize)),
            k: [3, 4],
        },
    ];
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        sum_0(
            (w[(0) as usize].v.p.as_mut_ptr()).cast_const(),
            2_usize,
            ::std::mem::size_of::<W>(),
        ) as f64,
    );
    scale_1(
        w[(0) as usize].v.p.as_mut_ptr(),
        2_usize,
        ::std::mem::size_of::<W>(),
    );
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        w[(1) as usize].v.p[(0) as usize] as f64,
    );
    let mut n: i32 = 3;
    let mut buf: [[u32; 3]; 3] = [
        [1_u32, 2_u32, 3_u32],
        [4_u32, 5_u32, 6_u32],
        [7_u32, 8_u32, 9_u32],
    ];
    {
        let mut i: i32 = 2;
        'loop_: while (i) >= (1) {
            'for_body: {
                {
                    let mut __tmp_0 = {
                        (buf.as_mut_ptr().offset((i) as isize) as *mut u32) as *mut ::libc::c_void
                    };
                    let mut __tmp_1 = {
                        (buf.as_mut_ptr().offset(((i) + (1)) as isize) as *mut u32)
                            as *const ::libc::c_void
                    };
                    let mut __tmp_2 = {
                        ((((n) - (i)) - (1)) as usize)
                            .wrapping_mul(::std::mem::size_of::<[u32; 3]>() as usize)
                    };
                    if (__tmp_2) != 0 {
                        ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
                    }
                    (__tmp_0)
                };
                n.prefix_dec();
            }
            i.prefix_dec();
        }
    }
    let mut end: *mut u32 =
        (buf.as_mut_ptr().offset((3) as isize) as *mut u32).offset((0) as isize) as *mut u32;
    libc::printf(
        c"%u %d\n".as_ptr() as *const libc::c_char,
        buf[(1) as usize][(0) as usize],
        ((end) == (buf[(2) as usize].as_mut_ptr().offset((3) as isize))) as i32,
    );
    0
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<V>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut V {
    let self_ = self_.as_ptr() as *mut CxxAllocator<V>;
    return <CxxAllocator<V> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<V>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<V>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<V>() as u64) as usize;
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<V>>,
    mut object: *mut V,
    args: RvalueRef<V>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<V>;
    let args = args.as_ptr() as *mut V;
    {
        let __p: *mut V = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<V>>, mut object: *mut V) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<V>;
}
impl Constructor<(RvalueRef<Self>,)> for V {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
