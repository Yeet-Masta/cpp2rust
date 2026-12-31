#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn run_0(
    mut argc: i32,
    mut argv: *mut *mut libc::c_char,
    mut shorts: *const libc::c_char,
) {
    let mut c: i32 = 0_i32;
    (*libcc2rs::optind_unsafe()) = 0;
    'loop_: while (({
        c = libc::getopt((argc), ((argv).cast_const()), (shorts));
        c
    }) != (-1_i32))
    {
        libc::printf(
            (c"%d:%s:%d:%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c),
            (if !(*libcc2rs::optarg_unsafe()).is_null() {
                (*libcc2rs::optarg_unsafe())
            } else {
                c"-".as_ptr().cast_mut()
            }),
            (*libcc2rs::optind_unsafe()),
            (if (((c) == ('?' as i32)) || ((c) == (':' as i32))) {
                (*libcc2rs::optopt_unsafe())
            } else {
                0
            }),
        );
    }
    libc::printf((c"|".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    {
        let mut i: i32 = (*libcc2rs::optind_unsafe());
        'loop_: while ((i) < (argc)) {
            'for_body: {
                libc::printf(
                    (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*argv.offset((i) as isize)),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
pub unsafe fn run_long_1(
    mut argc: i32,
    mut argv: *mut *mut libc::c_char,
    mut shorts: *const libc::c_char,
    mut only: i32,
) {
    let mut c: i32 = 0_i32;
    let mut index: i32 = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut verbose_2)) = 0;
    (*libcc2rs::optind_unsafe()) = 0;
    'loop_: while (({
        c = if (only != 0) {
            libcc2rs::getopt_long_only(
                (argc),
                ((argv).cast_const()),
                (shorts),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut options_3)).as_ptr()),
                (&mut index as *mut i32),
            )
        } else {
            libc::getopt_long(
                (argc),
                ((argv).cast_const()),
                (shorts),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut options_3)).as_ptr()),
                (&mut index as *mut i32),
            )
        };
        c
    }) != (-1_i32))
    {
        libc::printf(
            (c"%d:%s:%d:%d:%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c),
            (if !(*libcc2rs::optarg_unsafe()).is_null() {
                (*libcc2rs::optarg_unsafe())
            } else {
                c"-".as_ptr().cast_mut()
            }),
            (*libcc2rs::optind_unsafe()),
            (index),
            (if (((c) == ('?' as i32)) || ((c) == (':' as i32))) {
                (*libcc2rs::optopt_unsafe())
            } else {
                0
            }),
        );
    }
    libc::printf(
        (c"| %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut verbose_2)),
    );
    {
        let mut i: i32 = (*libcc2rs::optind_unsafe());
        'loop_: while ((i) < (argc)) {
            'for_body: {
                libc::printf(
                    (c" %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*argv.offset((i) as isize)),
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf((c"\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
static mut verbose_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut options_3: std::cell::LazyCell<[::libc::option; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ({
                let mut __record: ::libc::option = std::mem::zeroed();
                __record.name = (c"verbose".as_ptr().cast_mut()).cast_const();
                __record.flag =
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut verbose_2))
                        as *mut i32);
                __record.val = 7;
                __record
            }),
            ({
                let mut __record: ::libc::option = std::mem::zeroed();
                __record.name = (c"output".as_ptr().cast_mut()).cast_const();
                __record.has_arg = 1;
                __record.flag = std::ptr::null_mut();
                __record.val = ('o' as i32);
                __record
            }),
            ({
                let mut __record: ::libc::option = std::mem::zeroed();
                __record.name = (c"optional".as_ptr().cast_mut()).cast_const();
                __record.has_arg = 2;
                __record.flag = std::ptr::null_mut();
                __record.val = ('p' as i32);
                __record
            }),
            ({
                let mut __record: ::libc::option = std::mem::zeroed();
                __record.name = (c"version".as_ptr().cast_mut()).cast_const();
                __record.flag = std::ptr::null_mut();
                __record.val = ('V' as i32);
                __record
            }),
            std::mem::zeroed(),
        ]
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut argv: [*mut libc::c_char; 10] = [
            c"prog".as_ptr().cast_mut(),
            c"-a".as_ptr().cast_mut(),
            c"x".as_ptr().cast_mut(),
            c"-bval".as_ptr().cast_mut(),
            c"-c".as_ptr().cast_mut(),
            c"arg".as_ptr().cast_mut(),
            c"y".as_ptr().cast_mut(),
            c"-abz".as_ptr().cast_mut(),
            c"z".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 10]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"ab:c:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 7] = [
            c"prog".as_ptr().cast_mut(),
            c"x".as_ptr().cast_mut(),
            c"-a".as_ptr().cast_mut(),
            c"--".as_ptr().cast_mut(),
            c"-b".as_ptr().cast_mut(),
            c"y".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 7]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"ab:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 4] = [
            c"prog".as_ptr().cast_mut(),
            c"x".as_ptr().cast_mut(),
            c"-a".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"+ab:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 5] = [
            c"prog".as_ptr().cast_mut(),
            c"x".as_ptr().cast_mut(),
            c"-a".as_ptr().cast_mut(),
            c"y".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 5]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"-ab:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 4] = [
            c"prog".as_ptr().cast_mut(),
            c"-z".as_ptr().cast_mut(),
            c"-b".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"ab:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 4] = [
            c"prog".as_ptr().cast_mut(),
            c"-z".as_ptr().cast_mut(),
            c"-b".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c":ab:".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 6] = [
            c"prog".as_ptr().cast_mut(),
            c"-dfoo".as_ptr().cast_mut(),
            c"-d".as_ptr().cast_mut(),
            c"foo".as_ptr().cast_mut(),
            c"-".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_0(
            argc,
            argv.as_mut_ptr(),
            (c"d::".as_ptr().cast_mut()).cast_const(),
        );
    }
    {
        let mut argv: [*mut libc::c_char; 11] = [
            c"prog".as_ptr().cast_mut(),
            c"--verbose".as_ptr().cast_mut(),
            c"in".as_ptr().cast_mut(),
            c"--output=f".as_ptr().cast_mut(),
            c"--out".as_ptr().cast_mut(),
            c"g".as_ptr().cast_mut(),
            c"-ofile".as_ptr().cast_mut(),
            c"--optional".as_ptr().cast_mut(),
            c"h".as_ptr().cast_mut(),
            c"--optional=i".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 11]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_long_1(
            argc,
            argv.as_mut_ptr(),
            (c"o:p::".as_ptr().cast_mut()).cast_const(),
            0,
        );
    }
    {
        let mut argv: [*mut libc::c_char; 6] = [
            c"prog".as_ptr().cast_mut(),
            c"--ver".as_ptr().cast_mut(),
            c"--nope".as_ptr().cast_mut(),
            c"--verbose=3".as_ptr().cast_mut(),
            c"--output".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_long_1(
            argc,
            argv.as_mut_ptr(),
            (c"o:".as_ptr().cast_mut()).cast_const(),
            0,
        );
    }
    {
        let mut argv: [*mut libc::c_char; 7] = [
            c"prog".as_ptr().cast_mut(),
            c"--v".as_ptr().cast_mut(),
            c"--version".as_ptr().cast_mut(),
            c"--".as_ptr().cast_mut(),
            c"-o".as_ptr().cast_mut(),
            c"q".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 7]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_long_1(
            argc,
            argv.as_mut_ptr(),
            (c"o:".as_ptr().cast_mut()).cast_const(),
            0,
        );
    }
    {
        let mut argv: [*mut libc::c_char; 8] = [
            c"prog".as_ptr().cast_mut(),
            c"-verbose".as_ptr().cast_mut(),
            c"-output".as_ptr().cast_mut(),
            c"f".as_ptr().cast_mut(),
            c"-o".as_ptr().cast_mut(),
            c"g".as_ptr().cast_mut(),
            c"-x".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 8]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_long_1(
            argc,
            argv.as_mut_ptr(),
            (c"o:".as_ptr().cast_mut()).cast_const(),
            1,
        );
    }
    (*libcc2rs::opterr_unsafe()) = 0;
    {
        let mut argv: [*mut libc::c_char; 4] = [
            c"prog".as_ptr().cast_mut(),
            c"--nope".as_ptr().cast_mut(),
            c"-q".as_ptr().cast_mut(),
            std::ptr::null_mut(),
        ];
        let mut argc: i32 = ((((::std::mem::size_of::<[*mut libc::c_char; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<*mut libc::c_char>() as usize))
            as usize)
            .wrapping_sub(1_usize)) as i32);
        run_long_1(
            argc,
            argv.as_mut_ptr(),
            (c"".as_ptr().cast_mut()).cast_const(),
            0,
        );
    }
    let mut p: *mut i32 = (&mut (*libcc2rs::optind_unsafe()) as *mut i32);
    (*p) = 5;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::optind_unsafe()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
