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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct item {
    pub key: i32,
    pub name: *const libc::c_char,
}
pub unsafe fn by_key_0(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    let mut x: i32 = (*(a as *const item)).key;
    let mut y: i32 = (*(b as *const item)).key;
    return ((((x) > (y)) as i32) - (((x) < (y)) as i32));
}
pub unsafe fn by_arg_1(
    mut a: *const ::libc::c_void,
    mut b: *const ::libc::c_void,
    mut arg: *mut ::libc::c_void,
) -> i32 {
    let mut m: i32 = (*(arg as *mut i32));
    return (((*(a as *const i32)) % (m)) - ((*(b as *const i32)) % (m)));
}
pub unsafe fn by_string_2(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return libc::strcmp(
        (*(a as *const *const libc::c_char)),
        (*(b as *const *const libc::c_char)),
    );
}
pub unsafe fn by_int_3(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return ((*(a as *const i32)) - (*(b as *const i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut items: [item; 5] = [
        item {
            key: 3,
            name: (c"c".as_ptr().cast_mut()).cast_const(),
        },
        item {
            key: 1,
            name: (c"a".as_ptr().cast_mut()).cast_const(),
        },
        item {
            key: 3,
            name: (c"d".as_ptr().cast_mut()).cast_const(),
        },
        item {
            key: 2,
            name: (c"b".as_ptr().cast_mut()).cast_const(),
        },
        item {
            key: 1,
            name: (c"e".as_ptr().cast_mut()).cast_const(),
        },
    ];
    libc::qsort(
        (items.as_mut_ptr() as *mut ::libc::c_void),
        (5_usize),
        (::std::mem::size_of::<item>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(by_key_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                libc::printf(
                    (c"%d%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (items[(i) as usize].key),
                    (items[(i) as usize].name),
                );
            }
            i.prefix_inc();
        }
    }
    let mut words: [*const libc::c_char; 7] = [
        (c"pear".as_ptr().cast_mut()).cast_const(),
        (c"apple".as_ptr().cast_mut()).cast_const(),
        (c"fig".as_ptr().cast_mut()).cast_const(),
        (c"date".as_ptr().cast_mut()).cast_const(),
        (c"cherry".as_ptr().cast_mut()).cast_const(),
        (c"banana".as_ptr().cast_mut()).cast_const(),
        (c"kiwi".as_ptr().cast_mut()).cast_const(),
    ];
    libc::qsort(
        (words.as_mut_ptr() as *mut ::libc::c_void),
        (7_usize),
        (::std::mem::size_of::<*const libc::c_char>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(by_string_2 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                libc::printf(
                    (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (words[(i) as usize]),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut ints: [i32; 8] = [17, 4, 23, 8, 15, 42, 16, 0_i32];
    let mut mod_: i32 = 5;
    libc::qsort_r(
        (ints.as_mut_ptr() as *mut ::libc::c_void),
        (7_usize),
        (::std::mem::size_of::<i32>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(
                *const ::libc::c_void,
                *const ::libc::c_void,
                *mut ::libc::c_void,
            ) -> i32,
        >(
            (Some(
                by_arg_1
                    as unsafe fn(
                        *const ::libc::c_void,
                        *const ::libc::c_void,
                        *mut ::libc::c_void,
                    ) -> i32,
            ))
            .expect("ub: null fn pointer call") as *const (),
        )),
        ((&mut mod_ as *mut i32) as *mut ::libc::c_void),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (ints[(i) as usize]),
                );
            }
            i.prefix_inc();
        }
    }
    let mut n: usize = 7_usize;
    let mut key: i32 = 8;
    let mut p: *mut i32 = (libcc2rs::lfind(
        ((&mut key as *mut i32) as *const ::libc::c_void),
        (ints.as_mut_ptr() as *const ::libc::c_void),
        (&mut n as *mut usize),
        (::std::mem::size_of::<i32>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(by_int_3 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    ) as *mut i32);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (if !(p).is_null() {
            ((((p as usize)
                .wrapping_sub(ints.as_mut_ptr() as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32)
        } else {
            -1_i32
        }),
    );
    key = 99;
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::lfind(
            ((&mut key as *mut i32) as *const ::libc::c_void),
            (ints.as_mut_ptr() as *const ::libc::c_void),
            (&mut n as *mut usize),
            (::std::mem::size_of::<i32>()),
            Some(std::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
            >(
                (Some(by_int_3 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                    .expect("ub: null fn pointer call") as *const (),
            )),
        ))
        .is_null()) as i32),
    );
    p = (libcc2rs::lsearch(
        ((&mut key as *mut i32) as *const ::libc::c_void),
        (ints.as_mut_ptr() as *mut ::libc::c_void),
        (&mut n as *mut usize),
        (::std::mem::size_of::<i32>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(by_int_3 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    ) as *mut i32);
    libc::printf(
        (c"%d %zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((p as usize)
            .wrapping_sub(ints.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32),
        (n),
        (ints[(7) as usize]),
    );
    let mut big: *mut i32 =
        (c_malloc(((5000_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
            as *mut i32);
    let mut x: u32 = 1_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5000)) {
            'for_body: {
                x = ((x).wrapping_mul((1103515245_u32 as u32))).wrapping_add((12345_u32 as u32));
                (*big.offset((i) as isize)) = ((((x) >> (8)) as i32) % (100000));
            }
            i.prefix_inc();
        }
    }
    libc::qsort(
        (big as *mut ::libc::c_void),
        (5000_usize),
        (::std::mem::size_of::<i32>()),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(by_int_3 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    );
    let mut ok: i32 = 1;
    {
        let mut i: i32 = 1;
        'loop_: while ((i) < (5000)) {
            'for_body: {
                ok &= (((*big.offset(((i) - (1)) as isize)) <= (*big.offset((i) as isize))) as i32);
            }
            i.prefix_inc();
        }
    }
    big = (libc::reallocarray(
        (big as *mut ::libc::c_void),
        (6000_usize),
        (::std::mem::size_of::<i32>()),
    ) as *mut i32);
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ok),
        (*big.offset((0) as isize)),
        (*big.offset((4999) as isize)),
    );
    c_free((big as *mut ::libc::c_void));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::reallocarray((0 as *mut ::libc::c_void), (-1_i32 as usize), (16_usize))).is_null())
            as i32),
    );
    let mut paths: [*const libc::c_char; 13] = [
        (c"/usr/lib".as_ptr().cast_mut()).cast_const(),
        (c"/usr/".as_ptr().cast_mut()).cast_const(),
        (c"usr".as_ptr().cast_mut()).cast_const(),
        (c"/".as_ptr().cast_mut()).cast_const(),
        (c".".as_ptr().cast_mut()).cast_const(),
        (c"..".as_ptr().cast_mut()).cast_const(),
        (c"".as_ptr().cast_mut()).cast_const(),
        (c"//".as_ptr().cast_mut()).cast_const(),
        (c"a//b//".as_ptr().cast_mut()).cast_const(),
        (c"/a".as_ptr().cast_mut()).cast_const(),
        (c"//a".as_ptr().cast_mut()).cast_const(),
        (c"a/b/c".as_ptr().cast_mut()).cast_const(),
        (c"///".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (13)) {
            'for_body: {
                let mut b: [libc::c_char; 32] = [(0 as libc::c_char); 32];
                let mut d: [libc::c_char; 32] = [(0 as libc::c_char); 32];
                libc::strcpy((b.as_mut_ptr()), (paths[(i) as usize]));
                libc::strcpy((d.as_mut_ptr()), (paths[(i) as usize]));
                libc::printf(
                    (c"%s,".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (libcc2rs::basename((b.as_mut_ptr()))),
                );
                libc::printf(
                    (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (libcc2rs::dirname((d.as_mut_ptr()))),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    let mut end: *mut libc::c_char = std::ptr::null_mut();
    let mut big_int: i64 = libc::strtoll(
        ((c"-77x".as_ptr().cast_mut()).cast_const()),
        (&mut end as *mut *mut libc::c_char),
        (10),
    );
    libc::printf(
        (c"%jd %s %ju %jd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (big_int),
        (end),
        (libc::strtoull(
            ((c"ff".as_ptr().cast_mut()).cast_const()),
            (std::ptr::null_mut()),
            (16),
        )),
        ((-3_i32 as i64).abs()),
    );
    let mut u: ::libc::utsname = std::mem::zeroed();
    libc::printf(
        (c"%d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::uname((&mut u as *mut ::libc::utsname) as *mut ::libc::utsname)),
        (u.sysname.as_mut_ptr()),
        (((u.release[(0) as usize] as i32) != (0)) as i32),
    );
    let mut t: ::libc::timespec = std::mem::zeroed();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::clock_getres((libc::CLOCK_MONOTONIC), (&mut t as *mut ::libc::timespec))),
        (((t.tv_nsec) > (0_i64)) as i32),
    );
    let mut dir: [libc::c_char; 20] = std::mem::transmute(*b"cpp2rust_dir_XXXXXX\0");
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::mkdtemp((dir.as_mut_ptr()))) == (dir.as_mut_ptr())) as i32),
    );
    let mut st: ::libc::stat = std::mem::zeroed();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((libc::stat(
            ((dir.as_mut_ptr()).cast_const()),
            (&mut st as *mut ::libc::stat),
        )) == (0))
            && (((st.st_mode) & (61440_u32)) == ((16384) as u32))) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::rmdir(((dir.as_mut_ptr()).cast_const()))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getenv(((c"CPP2RUST_NOT_SET".as_ptr().cast_mut()).cast_const()))).is_null())
            as i32),
    );
    let mut fds: [i32; 2] = [0_i32; 2];
    if (libc::pipe((fds.as_mut_ptr())) != 0) {
        return 1;
    }
    let mut a: [libc::c_char; 4] = [0 as libc::c_char; 4];
    let mut b: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut out: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"hel".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"lo, w".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 5_usize;
            __record
        }),
    ];
    let mut in_: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (a.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (b.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 7_usize;
            __record
        }),
    ];
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::writev(
            fds[(1) as usize] as i32,
            (out.as_mut_ptr()).cast_const() as *const ::libc::iovec,
            2 as i32,
        )),
    );
    libc::printf(
        (c"%zd %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::readv(
            fds[(0) as usize] as i32,
            (in_.as_mut_ptr()).cast_const() as *const ::libc::iovec,
            2 as i32,
        )),
        (a.as_mut_ptr()),
        (b.as_mut_ptr()),
    );
    libc::close((fds[(0) as usize]));
    libc::close((fds[(1) as usize]));
    let mut fd: i32 = libc::open(
        (c"cpp2rust_uio.tmp".as_ptr().cast_mut()).cast_const() as *const i8,
        (((::libc::O_RDWR) | (::libc::O_CREAT)) | (::libc::O_TRUNC)) as i32,
        (384),
    );
    let mut c: [libc::c_char; 6] = [0 as libc::c_char; 6];
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pwrite(
            fd as i32,
            (c"abcdef".as_ptr().cast_mut() as *const ::libc::c_void) as *const ::libc::c_void,
            6_usize as usize,
            (0 as ::libc::off_t) as i64,
        )),
    );
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pwrite(
            fd as i32,
            (c"XY".as_ptr().cast_mut() as *const ::libc::c_void) as *const ::libc::c_void,
            2_usize as usize,
            (2 as ::libc::off_t) as i64,
        )),
    );
    libc::printf(
        (c"%zd %s %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pread(
            fd as i32,
            (c.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
            5_usize as usize,
            (1 as ::libc::off_t) as i64,
        )),
        (c.as_mut_ptr()),
        ((libc::lseek((fd), (0 as ::libc::off_t), (::libc::SEEK_CUR))) as i64),
    );
    libc::close((fd));
    libc::unlink(((c"cpp2rust_uio.tmp".as_ptr().cast_mut()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
