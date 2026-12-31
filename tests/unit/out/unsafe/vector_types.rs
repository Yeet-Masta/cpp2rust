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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct body {
    pub at: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    pub speed: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    pub tag: libc::c_char,
}
pub unsafe fn advance_0(
    mut b: *mut body,
    mut dt: f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    (*b).at += (((*b).speed) * (<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::splat(dt)));
    return (*b).at;
}
pub unsafe fn dot_1(
    mut a: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut b: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) -> f32 {
    let mut p: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ((a) * (b));
    return ((((p.lanes[(0) as usize]) + (p.lanes[(1) as usize])) + (p.lanes[(2) as usize]))
        + (p.lanes[(3) as usize]));
}
pub unsafe fn show_2(mut v: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (v.lanes[(i) as usize]),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
}
pub unsafe fn sum_3(mut p: *const f32, mut n: i32) -> f32 {
    let mut s: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut i: i32 = 0;
    'loop_: while (((i) + (4)) <= (n)) {
        'for_body: {
            let mut x: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
            {
                let mut __tmp_0 = {
                    ((&mut x as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                        as *mut ::libc::c_void)
                };
                let mut __tmp_1 = { (p.offset((i) as isize) as *const ::libc::c_void) };
                if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0
                {
                    ::std::ptr::copy_nonoverlapping(
                        (__tmp_1),
                        (__tmp_0),
                        (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>(
                        )),
                    )
                }
                (__tmp_0)
            };
            s += (x).clone();
        }
        i += 4;
    }
    let mut r: f32 = ((((s.lanes[(0) as usize]) + (s.lanes[(1) as usize]))
        + (s.lanes[(2) as usize]))
        + (s.lanes[(3) as usize]));
    'loop_: while ((i) < (n)) {
        'for_body: {
            r += (*p.offset((i) as isize));
        }
        i.prefix_inc();
    }
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::new([1, -2_i32, 3, 4]);
    let mut b: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = (((a)
        * (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2)))
        + (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1)));
    show_2(b);
    show_2(
        ((a).clone()).lanes_gt(<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(
            2,
        )),
    );
    show_2(((a).clone()).lanes_eq((b).clone()));
    show_2(-a);
    show_2(!a);
    show_2(((a) << (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2))));
    show_2(((a) >> (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1))));
    show_2(((a) % (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2))));
    show_2(
        (((a) & (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(3)))
            | (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(8))),
    );
    show_2(((b) - ((a) / (<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(2)))));
    a.lanes[(1) as usize] = 40;
    a.lanes[(2) as usize].postfix_inc();
    a += (b).clone();
    a <<= <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1);
    show_2(a);
    let mut u: ::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::new([
            4294967295_u32,
            2_u32,
            3_u32,
            4_u32,
        ]);
    u += <::libcc2rs::Vector<[u32; 4], ::libcc2rs::Align16>>::splat(1_u32);
    libc::printf(
        (c"%u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (u.lanes[(0) as usize]),
        (u.lanes[(3) as usize]),
    );
    let mut f: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1.5_f32, 2_f32, 3_f32, 4_f32]);
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (({
            let _a: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = f;
            let _b: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = f;
            dot_1(_a, _b)
        }) as f64),
        (f.lanes[(2) as usize] as f64),
    );
    let mut body: body = body {
        at: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([0_f32, 0_f32, 0_f32, 1_f32]),
        speed: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([
            1_f32, 2_f32, 3_f32, 0_f32,
        ]),
        tag: (('t' as i32) as libc::c_char),
    };
    advance_0((&mut body as *mut body), 0.5_f32);
    let mut at: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        advance_0((&mut body as *mut body), 0.5_f32);
    libc::printf(
        (c"%g %g %g %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (at.lanes[(0) as usize] as f64),
        (at.lanes[(1) as usize] as f64),
        (body.at.lanes[(2) as usize] as f64),
        (::std::mem::size_of::<body>()),
        (::std::mem::align_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
    );
    let mut data: [f32; 7] = [1_f32, 2_f32, 3_f32, 4_f32, 5_f32, 6_f32, 7_f32];
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum_3((data.as_mut_ptr()).cast_const(), 7) as f64),
    );
    let mut bits: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((f).clone());
    libc::printf(
        (c"%#x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (bits.lanes[(0) as usize]),
    );
    let mut two: u64 = ::libcc2rs::bit_cast::<::libcc2rs::Vector<[i32; 2], ::libcc2rs::Align8>, u64>(
        <::libcc2rs::Vector<[i32; 2], ::libcc2rs::Align8>>::new([1, 2]),
    );
    libc::printf(
        (c"%#llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (two as u64),
    );
    let mut shuffled: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::shuffle(
            (a).clone(),
            (b).clone(),
            [3, 2, 5, 4],
        );
    show_2(shuffled);
    show_2(<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::convert_from((f).clone()));
    let mut bytes: ::libcc2rs::Vector<[u8; 16], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[u8; 16], ::libcc2rs::Align16>>::from_first([0_u8]);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                bytes.lanes[(i) as usize] = (((i) * (20)) as u8);
            }
            i.prefix_inc();
        }
    }
    bytes += <::libcc2rs::Vector<[u8; 16], ::libcc2rs::Align16>>::splat(10_u8);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (bytes.lanes[(15) as usize] as i32),
        (bytes.lanes[(2) as usize] as i32),
    );
    let mut p: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1_f32, 2_f32, 3_f32, 4_f32]);
    p.lanes[(0) as usize] = 10_f32;
    {
        let __lanes = <::libcc2rs::Vector<[f32; 2], ::libcc2rs::Align8>>::pick((p).clone(), [1, 0]);
        p.put([2, 3], __lanes);
    };
    libc::printf(
        (c"%g %g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.lanes[(0) as usize] as f64),
        (p.lanes[(1) as usize] as f64),
        (p.lanes[(2) as usize] as f64),
        (p.lanes[(3) as usize] as f64),
    );
    let mut q: ::libcc2rs::Vector<[f32; 3], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 3], ::libcc2rs::Align16>>::pick((p).clone(), [2, 1, 0]);
    libc::printf(
        (c"%g %g %g %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (q.lanes[(0) as usize] as f64),
        (q.lanes[(1) as usize] as f64),
        (q.lanes[(2) as usize] as f64),
        (::std::mem::size_of::<::libcc2rs::Vector<[f32; 3], ::libcc2rs::Align16>>()),
    );
    let mut h: ::libcc2rs::Vector<[f32; 2], ::libcc2rs::Align8> =
        <::libcc2rs::Vector<[f32; 2], ::libcc2rs::Align8>>::pick((p).clone(), [2, 3]);
    let mut joined: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([
            h.lanes[(0) as usize],
            h.lanes[(1) as usize],
            5_f32,
            6_f32,
        ]);
    libc::printf(
        (c"%g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (h.lanes[(0) as usize] as f64),
        (joined.lanes[(1) as usize] as f64),
        (joined.lanes[(3) as usize] as f64),
    );
    let mut grid: [::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 2] = [
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1_f32, 2_f32, 3_f32, 4_f32]),
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([5_f32, 6_f32, 7_f32, 8_f32]),
    ];
    let mut g: *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = grid.as_mut_ptr();
    (*g.offset((1) as isize)).lanes[(2) as usize] = 70_f32;
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*(g.offset((1) as isize))).lanes[(2) as usize] as f64),
        ((*(grid.as_mut_ptr() as *mut f32).offset((5) as isize)) as f64),
    );
    let mut lane: *mut f32 =
        ((&mut grid[(0) as usize] as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
            as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> as *mut f32)
            .offset((1) as isize);
    (*lane) = 20_f32;
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (grid[(0) as usize].lanes[(1) as usize] as f64),
    );
    let mut z: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([]);
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (z.lanes[(3) as usize] as f64),
    );
    let mut d: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::new([1_f64, 2_f64]);
    d /= <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::splat(4_f64);
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (d.lanes[(0) as usize]),
        (d.lanes[(1) as usize]),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
