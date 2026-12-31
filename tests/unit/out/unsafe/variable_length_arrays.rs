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
pub struct point {
    pub x: i32,
    pub y: i32,
}
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn next_1(mut n: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return n;
}
pub unsafe fn sum_2(mut n: i32, mut m: i32, mut a: *mut f64) -> f64 {
    let mut s: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (m)) {
                        'for_body: {
                            s += (*(a.offset(((i as i64) * (m as i64)) as isize))
                                .offset((j) as isize));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub unsafe fn multiply_3(
    mut n: i32,
    mut k: i32,
    mut m: i32,
    mut a: *const i32,
    mut b: *const i32,
    mut c: *mut i32,
) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (m)) {
                        'for_body: {
                            (*(c.offset(((i as i64) * (m as i64)) as isize))
                                .offset((j) as isize)) = 0;
                            {
                                let mut l: i32 = 0;
                                'loop_: while ((l) < (k)) {
                                    'for_body: {
                                        (*(c.offset(((i as i64) * (m as i64)) as isize))
                                            .offset((j) as isize)) += ((*(a
                                            .offset(((i as i64) * (k as i64)) as isize))
                                        .offset((l) as isize))
                                            * (*(b.offset(((l as i64) * (m as i64)) as isize))
                                                .offset((j) as isize)));
                                    }
                                    l.postfix_inc();
                                }
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn row_size_4(mut n: i32, mut rows: *mut i32) -> usize {
    let mut __length0: i64 = (n as i64);
    {
        n = 100;
        return ((__length0 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn reverse_5(mut s: *const libc::c_char) -> i32 {
    let mut n: usize = libc::strlen((s));
    let mut __length0: i64 = (((n).wrapping_add(1_usize)) as i64);
    let mut copy: Box<[libc::c_char]> = (0..__length0)
        .map(|_| (0 as libc::c_char))
        .collect::<Box<[libc::c_char]>>();
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (n)) {
            'for_body: {
                copy[(i)] = (*s.offset((((n).wrapping_sub(1_usize)).wrapping_sub(i)) as isize));
            }
            i.prefix_inc();
        }
    }
    copy[(n)] = (0 as libc::c_char);
    return libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (copy.as_mut_ptr()),
    );
}
pub unsafe fn recurse_6(mut n: i32) -> i32 {
    let mut __length0: i64 = (((n) + (1)) as i64);
    let mut a: Box<[i32]> = (0..__length0).map(|_| 0_i32).collect::<Box<[i32]>>();
    a[(n) as usize] = n;
    return if (n != 0) {
        ((recurse_6(((n) - (1)))) + (a[(n) as usize]))
    } else {
        a[(0) as usize]
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 0_i32;
    let mut m: i32 = 0_i32;
    let mut __length0: i64 = <i64>::default();
    let mut a: Box<[i32]> = Default::default();
    let mut __length1: i64 = <i64>::default();
    let mut grid: Box<[f64]> = Default::default();
    let mut row: *mut f64 = std::ptr::null_mut();
    let mut heap: *mut f64 = std::ptr::null_mut();
    let mut __length2: i64 = <i64>::default();
    let mut cube: Box<[[i32; 2]]> = Default::default();
    let mut flat: *mut i32 = std::ptr::null_mut();
    let mut x: [[i32; 3]; 2] = [[0_i32; 3]; 2];
    let mut y: [[i32; 2]; 3] = [[0_i32; 2]; 3];
    let mut z: [[i32; 2]; 2] = [[0_i32; 2]; 2];
    let mut __length3: i64 = <i64>::default();
    let mut l1: Box<[i32]> = Default::default();
    let mut l2: Box<[i32]> = Default::default();
    let mut names: Box<[*const libc::c_char]> = Default::default();
    let mut k: i32 = 0_i32;
    let mut __length5: i64 = <i64>::default();
    let mut again: Box<[i32]> = Default::default();
    let mut other: Box<[f64]> = Default::default();
    let mut pick: *mut f64 = std::ptr::null_mut();
    let mut fn_: Option<unsafe fn(i32, i32, *mut f64) -> f64> = None;
    let mut __length7: i64 = <i64>::default();
    let mut uneven: Box<[[i32; 3]]> = Default::default();
    let mut u: *mut [i32; 3] = std::ptr::null_mut();
    goto_block!({
        '__entry: {
            n = 3;
            m = 4;
            __length0 = (n as i64);
            a = (0..__length0).map(|_| 0_i32).collect::<Box<[i32]>>();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (n)) {
                    'for_body: {
                        a[(i) as usize] = ((i) * (i));
                    }
                    i.prefix_inc();
                }
            }
            n = 10;
            libc::printf(
                (c"%zu %zu %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((__length0 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                (((__length0 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))),
                (a[(2) as usize]),
                (*(a.as_mut_ptr().offset((1) as isize))),
            );
            n = 3;
            __length1 = (n as i64);
            grid = (0..((__length1) * (m as i64)))
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (n)) {
                    'for_body: {
                        {
                            let mut j: i32 = 0;
                            'loop_: while ((j) < (m)) {
                                'for_body: {
                                    (*(grid
                                        .as_mut_ptr()
                                        .offset(((i as i64) * (m as i64)) as isize))
                                    .offset((j) as isize)) = ((((i) * (m)) + (j)) as f64);
                                }
                                j.prefix_inc();
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
            libc::printf(
                (c"%g %zu %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (sum_2(n, m, (grid.as_mut_ptr() as *mut f64))),
                ((((__length1) * (m as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                (((m as i64) as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                (::std::mem::size_of::<f64>()),
            );
            row = (grid.as_mut_ptr() as *mut f64);
            row = (row).wrapping_add((m as i64) as usize);
            libc::printf(
                (c"%g %g ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*(row).offset((1) as isize)),
                (*(row.offset(((1_i64) * (m as i64)) as isize)).offset((2) as isize)),
            );
            (({
                row = (row).wrapping_add((m as i64) as usize);
                row
            })
            .offset(-((m as i64) as isize)));
            libc::printf(
                (c"%g %td ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*(row.offset(((0_i64) * (m as i64)) as isize)).offset((0) as isize)),
                ((((row as usize)
                    .wrapping_sub(grid.as_mut_ptr() as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<f64>().cast_signed()) as i64)
                    / (m as i64)),
            );
            row = (row).wrapping_sub(((2_i64) * (m as i64)) as usize);
            libc::printf(
                (c"%g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*row),
                (((row) == (grid.as_mut_ptr() as *mut f64)) as i32),
            );
            heap = (c_malloc(
                ((((n as i64) * (m as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
            ) as *mut f64);
            {
                let mut __tmp_0 = { (heap as *mut ::libc::c_void) };
                let mut __tmp_1 = { (grid.as_mut_ptr() as *const ::libc::c_void) };
                let mut __tmp_2 = {
                    ((((__length1) * (m as i64)) as usize)
                        .wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                };
                if (__tmp_2) != 0 {
                    ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (__tmp_2))
                }
                (__tmp_0)
            };
            libc::printf(
                (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (sum_2(n, m, (heap as *mut f64))),
            );
            c_free((heap as *mut ::libc::c_void));
            __length2 = (n as i64);
            cube = (0..(((2_i64) * (__length2)) * (m as i64)))
                .map(|_| [0_i32; 2])
                .collect::<Box<[[i32; 2]]>>();
            {
                let mut __tmp_3 = { (cube.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = (__tmp_3) as *mut u8;
                for offset in 0..(((((2_i64) * (__length2)) * (m as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<[i32; 2]>() as usize)))
                {
                    *byte_0.offset(offset as isize) = (0) as u8;
                }
                (__tmp_3)
            };
            (*((cube
                .as_mut_ptr()
                .offset(((1_i64) * ((__length2) * (m as i64))) as isize))
            .offset(((2_i64) * (m as i64)) as isize))
            .offset((3) as isize))[(1) as usize] = 7;
            flat = (cube.as_mut_ptr() as *mut i32);
            libc::printf(
                (c"%zu %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (((((2_i64) * (__length2)) * (m as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<[i32; 2]>() as usize))),
                (*flat.offset((((((2) * (3)) * (4)) * (2)) - (1)) as isize)),
                ((*(((cube
                    .as_mut_ptr()
                    .offset(((1_i64) * ((__length2) * (m as i64))) as isize))
                .offset(((0_i64) * ((__length2) * (m as i64))) as isize))
                .offset(((2_i64) * (m as i64)) as isize))
                .offset((3) as isize))[(1) as usize]),
            );
            x = [[1, 2, 3], [4, 5, 6]];
            y = [[1, 0], [0, 1], [1, 1]];
            multiply_3(
                2,
                3,
                2,
                (x.as_mut_ptr() as *const i32),
                (y.as_mut_ptr() as *const i32),
                (z.as_mut_ptr() as *mut i32),
            );
            libc::printf(
                (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (z[(0) as usize][(0) as usize]),
                (z[(0) as usize][(1) as usize]),
                (z[(1) as usize][(0) as usize]),
                (z[(1) as usize][(1) as usize]),
            );
            libc::printf(
                (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (row_size_4(4, std::ptr::null_mut())),
            );
            __length3 = (next_1(5) as i64);
            l1 = (0..__length3).map(|_| 0_i32).collect::<Box<[i32]>>();
            l2 = (0..__length3).map(|_| 0_i32).collect::<Box<[i32]>>();
            {
                l1[(4) as usize] = 1;
                l2[(4) as usize] = 2
            };
            libc::printf(
                (c"%zu %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((__length3 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)),
                (l1[(4) as usize]),
                (l2[(4) as usize]),
            );
            libc::printf(
                (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((((next_1(6) as i64) as usize)
                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                .wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) as usize),
                )),
            );
            {
                let mut i: i32 = 1;
                'loop_: while ((i) <= (3)) {
                    'for_body: {
                        let mut __length4: i64 = (i as i64);
                        let mut points: Box<[point]> = (0..__length4)
                            .map(|_| <point>::default())
                            .collect::<Box<[point]>>();
                        points[((i) - (1)) as usize].x = i;
                        points[((i) - (1)) as usize].y = -i;
                        let mut last: *mut point =
                            (points.as_mut_ptr().offset(((i) - (1)) as isize) as *mut point);
                        libc::printf(
                            (c"%zu %d %d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            ((__length4 as usize)
                                .wrapping_mul((::std::mem::size_of::<point>() as usize))),
                            ((*last).x),
                            (points[((i) - (1)) as usize].y),
                        );
                    }
                    i.prefix_inc();
                }
            }
            libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
            reverse_5((c"variable".as_ptr().cast_mut()).cast_const());
            libc::printf(
                (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (recurse_6(10)),
            );
            names = (0..(m as i64))
                .map(|_| std::ptr::null())
                .collect::<Box<[*const libc::c_char]>>();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (m)) {
                    'for_body: {
                        names[(i) as usize] = (if (((i) % (2)) != 0) {
                            c"odd".as_ptr().cast_mut()
                        } else {
                            c"even".as_ptr().cast_mut()
                        })
                        .cast_const();
                    }
                    i.prefix_inc();
                }
            }
            libc::puts((names[(3) as usize]));
            k = 0;
        }
        'again: {
            __length5 = (((k) + (1)) as i64);
            again = (0..__length5).map(|_| 0_i32).collect::<Box<[i32]>>();
            again[(k) as usize] = k;
            if ((again[(k) as usize]) < (3)) {
                k.prefix_inc();
                goto!('again);
            }
            libc::printf(
                (c"%d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (again[(k) as usize]),
                ((__length5 as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
            );
            switch!(match k {
                __v if __v == 3 => {
                    {
                        let mut __length6: i64 = (k as i64);
                        let mut buf: Box<[libc::c_char]> = (0..__length6)
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>();
                        libc::snprintf(
                            buf.as_mut_ptr() as *mut libc::c_char,
                            ((__length6 as usize)
                                .wrapping_mul((::std::mem::size_of::<libc::c_char>() as usize)))
                                as usize,
                            (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            (12345),
                        );
                        libc::puts(((buf.as_mut_ptr()).cast_const()));
                    }
                }
                _ => {}
            });
            other = (0..((__length1) * (m as i64)))
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>();
            (*(other.as_mut_ptr().offset(((2_i64) * (m as i64)) as isize)).offset((3) as isize)) =
                1_f64;
            libc::printf(
                (c"%zu %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((((__length1) * (m as i64)) as usize)
                    .wrapping_mul((::std::mem::size_of::<f64>() as usize))),
                (*(other.as_mut_ptr().offset(((2_i64) * (m as i64)) as isize))
                    .offset((3) as isize)),
            );
            pick = (if ((n) > (2)) {
                grid.as_mut_ptr()
            } else {
                other.as_mut_ptr()
            } as *mut f64);
            libc::printf(
                (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (*(pick.offset(((1_i64) * (m as i64)) as isize)).offset((1) as isize)),
            );
            fn_ = (Some(sum_2 as unsafe fn(i32, i32, *mut f64) -> f64)
                as Option<unsafe fn(i32, i32, *mut f64) -> f64>);
            libc::printf(
                (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ({
                    let _arg1: i32 = m;
                    let _arg2: *mut f64 =
                        ((grid.as_mut_ptr().offset(((1_i64) * (m as i64)) as isize)) as *mut f64);
                    (fn_).unwrap()(1, _arg1, _arg2)
                }),
            );
            __length7 = (n as i64);
            uneven = (0..__length7)
                .map(|_| [0_i32; 3])
                .collect::<Box<[[i32; 3]]>>();
            uneven[(2) as usize][(1) as usize] = 5;
            u = uneven.as_mut_ptr().offset((2) as isize);
            libc::printf(
                (c"%d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*u)[(1) as usize]),
                ((__length7 as usize).wrapping_mul((::std::mem::size_of::<[i32; 3]>() as usize))),
            );
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
}
