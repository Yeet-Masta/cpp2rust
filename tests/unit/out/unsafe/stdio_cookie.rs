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
pub struct __cpp2rust_cookie_functions_struct {
    pub read: Option<unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize>,
    pub write: Option<unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize>,
    pub seek: Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::off_t, i32) -> i32>,
    pub close: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
}
pub unsafe fn __cpp2rust_fopencookie_of_0(
    mut cookie: *mut ::libc::c_void,
    mut mode: *const libc::c_char,
    mut functions: __cpp2rust_cookie_functions_struct,
) -> *mut ::libc::FILE {
    return libcc2rs::fopencookie(
        cookie,
        mode,
        libcc2rs::CookieFunctions {
            read: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize>,
                Option<
                    unsafe extern "C" fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize,
                >,
            >(functions.read),
            write: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize>,
                Option<
                    unsafe extern "C" fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize,
                >,
            >(functions.write),
            seek: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *mut i64, i32) -> i32>,
                Option<unsafe extern "C" fn(*mut ::libc::c_void, *mut i64, i32) -> i32>,
            >(functions.seek),
            close: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void) -> i32>,
                Option<unsafe extern "C" fn(*mut ::libc::c_void) -> i32>,
            >(functions.close),
        },
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct text {
    pub bytes: [libc::c_char; 10000],
    pub size: usize,
    pub position: usize,
    pub is_closed: i32,
}
pub unsafe fn read_text_1(
    mut cookie: *mut ::libc::c_void,
    mut to: *mut libc::c_char,
    mut size: usize,
) -> isize {
    let mut text: *mut text = cookie as *mut text;
    let mut rest: usize = ((*text).size).wrapping_sub((*text).position);
    if (size) > (rest) {
        size = rest;
    }
    if (size) > (100_usize) {
        size = 100_usize;
    }
    {
        let mut __tmp_0 = { to as *mut ::libc::c_void };
        let mut __tmp_1 = {
            (*text)
                .bytes
                .as_mut_ptr()
                .offset(((*text).position) as isize) as *const ::libc::c_void
        };
        if (size) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, size)
        }
        (__tmp_0)
    };
    (*text).position = ((*text).position).wrapping_add(size);
    return size as isize;
}
pub unsafe fn write_text_2(
    mut cookie: *mut ::libc::c_void,
    mut from: *const libc::c_char,
    mut size: usize,
) -> isize {
    let mut text: *mut text = cookie as *mut text;
    if (((*text).position).wrapping_add(size)) > (::std::mem::size_of::<[libc::c_char; 10000]>()) {
        return 0_isize;
    }
    {
        let mut __tmp_2 = {
            (*text)
                .bytes
                .as_mut_ptr()
                .offset(((*text).position) as isize) as *mut ::libc::c_void
        };
        let mut __tmp_3 = { from as *const ::libc::c_void };
        if (size) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, size)
        }
        (__tmp_2)
    };
    (*text).position = ((*text).position).wrapping_add(size);
    if ((*text).position) > ((*text).size) {
        (*text).size = (*text).position;
    }
    return size as isize;
}
pub unsafe fn seek_text_3(
    mut cookie: *mut ::libc::c_void,
    mut offset: *mut ::libc::off_t,
    mut whence: i32,
) -> i32 {
    let mut text: *mut text = cookie as *mut text;
    let mut position: ::libc::off_t = *offset;
    if (whence) == (::libc::SEEK_CUR) {
        position = ((position as usize).wrapping_add((*text).position)) as ::libc::off_t;
    }
    if (whence) == (::libc::SEEK_END) {
        position = ((position as usize).wrapping_add((*text).size)) as ::libc::off_t;
    }
    if ((position) < (0 as ::libc::off_t)) || ((position) > ((*text).size as ::libc::off_t)) {
        return -1_i32;
    }
    (*offset) = ({
        (*text).position = position as usize;
        (*text).position
    }) as ::libc::off_t;
    return 0;
}
pub unsafe fn close_text_4(mut cookie: *mut ::libc::c_void) -> i32 {
    (*(cookie as *mut text)).is_closed = 1;
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut text: *mut text = c_calloc(1_usize, ::std::mem::size_of::<text>()) as *mut text;
    let mut functions: __cpp2rust_cookie_functions_struct = __cpp2rust_cookie_functions_struct {
        read: Some(
            read_text_1 as unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize,
        ),
        write: Some(
            write_text_2 as unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize,
        ),
        seek: Some(seek_text_3 as unsafe fn(*mut ::libc::c_void, *mut ::libc::off_t, i32) -> i32),
        close: Some(close_text_4 as unsafe fn(*mut ::libc::c_void) -> i32),
    };
    let mut f: *mut ::libc::FILE = __cpp2rust_fopencookie_of_0(
        text as *mut ::libc::c_void,
        (c"w+".as_ptr().cast_mut()).cast_const(),
        functions,
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (100) {
            'for_body: {
                libc::fprintf(
                    f as *mut ::libc::FILE,
                    (c"line %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    i,
                );
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*text).size,
    );
    libc::fflush(f);
    libc::printf(
        (c"%zu %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*text).size,
        libc::ftell(f) as i64,
    );
    libc::rewind(f);
    let mut line: [libc::c_char; 100] = [0 as libc::c_char; 100];
    let mut count: i32 = 0;
    'loop_: while !(libc::fgets(
        line.as_mut_ptr(),
        ::std::mem::size_of::<[libc::c_char; 100]>() as i32,
        f,
    ))
    .is_null()
    {
        count.prefix_inc();
    }
    libc::printf(
        (c"%d %s%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        count,
        line.as_mut_ptr(),
        ((libc::feof(f)) != (0)) as i32,
        libc::ferror(f),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fseek(f, (5_i64) as ::libc::c_long, ::libc::SEEK_SET),
    );
    libc::printf(
        (c"%c %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        libc::ftell(f) as i64,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fseek(f, (-3_i32 as i64) as ::libc::c_long, ::libc::SEEK_END),
    );
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgets(
            line.as_mut_ptr(),
            ::std::mem::size_of::<[libc::c_char; 100]>() as i32,
            f,
        ),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::fseek(f, (-1_i32 as i64) as ::libc::c_long, ::libc::SEEK_SET)) == (-1_i32)) as i32,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fclose(f),
        (*text).is_closed,
    );
    f = __cpp2rust_fopencookie_of_0(
        text as *mut ::libc::c_void,
        (c"r".as_ptr().cast_mut()).cast_const(),
        __cpp2rust_cookie_functions_struct {
            read: Some(
                read_text_1 as unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize,
            ),
            write: None,
            seek: None,
            close: None,
        },
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fseek(f, (0_i64) as ::libc::c_long, ::libc::SEEK_SET),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fclose(f),
    );
    f = __cpp2rust_fopencookie_of_0(
        text as *mut ::libc::c_void,
        (c"w".as_ptr().cast_mut()).cast_const(),
        __cpp2rust_cookie_functions_struct {
            read: None,
            write: Some(
                write_text_2 as unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize,
            ),
            seek: None,
            close: None,
        },
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (20000) {
            'for_body: {
                libc::fputc('a' as i32, f);
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::ferror(f)) != (0)) as i32,
        libc::fclose(f),
    );
    c_free(text as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
