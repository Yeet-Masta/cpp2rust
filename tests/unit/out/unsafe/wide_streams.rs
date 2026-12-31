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
pub struct __mbstate_t_struct {
    pub __count: i32,
    pub __value: u32,
}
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
pub unsafe fn mbrtowc_0(
    mut to: *mut i32,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if ((ps).is_null()) {
        ps =
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_1)) as *mut __mbstate_t_struct);
    }
    if ((from).is_null()) {
        to = std::ptr::null_mut();
        from = (c"".as_ptr().cast_mut()).cast_const();
        size = 1_usize;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                (*ps).__value |=
                    ((((*from.offset((i) as isize)) as u8) as u32) << ((8) * ((*ps).__count)));
                (*ps).__count.prefix_inc();
                let mut c: i32 = libcc2rs::decode_character(((*ps).__value), ((*ps).__count));
                if ((c) != (-2_i32)) {
                    (*ps).__count = 0;
                    (*ps).__value = 0_u32;
                    if ((c) == (-1_i32)) {
                        return (-1_i32 as usize);
                    }
                    if (!((to).is_null())) {
                        (*to) = c;
                    }
                    return if ((c) == (0)) {
                        0_usize
                    } else {
                        (i).wrapping_add(1_usize)
                    };
                }
            }
            i.prefix_inc();
        }
    }
    return (-2_i32 as usize);
}
static mut internal_1: libcc2rs::LazyStatic<__mbstate_t_struct> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn wcrtomb_2(
    mut to: *mut libc::c_char,
    mut c: i32,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if (!((ps).is_null())) {
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
    }
    if ((to).is_null()) {
        return 1_usize;
    }
    let mut bytes: i64 = libcc2rs::encode_character((c));
    if ((bytes) < (0_i64)) {
        return (-1_i32 as usize);
    }
    let mut count: usize = (((bytes) >> (32)) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                (*to.offset((i) as isize)) =
                    ((((bytes) >> ((8_usize).wrapping_mul(i))) & (255_i64)) as libc::c_char);
            }
            i.prefix_inc();
        }
    }
    return count;
}
pub unsafe fn mbsnrtowcs_3(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut bytes: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if ((ps).is_null()) {
        ps =
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_4)) as *mut __mbstate_t_struct);
    }
    let mut state: __mbstate_t_struct = (*ps);
    let mut next: *const libc::c_char = (*from);
    let mut count: usize = 0_usize;
    'loop_: while (((to).is_null()) || ((count) < (size))) {
        let mut c: i32 = 0;
        let mut length: usize = mbrtowc_0(
            (&mut c as *mut i32),
            next,
            bytes,
            (&mut state as *mut __mbstate_t_struct),
        );
        if ((length) == (-1_i32 as usize)) {
            if (!((to).is_null())) {
                (*from) = next;
            }
            return (-1_i32 as usize);
        }
        if ((length) == (-2_i32 as usize)) {
            next = (next).wrapping_add(bytes as usize);
            break;
        }
        if (!((to).is_null())) {
            (*to.offset((count) as isize)) = c;
        }
        if ((length) == (0_usize)) {
            next = std::ptr::null();
            break;
        }
        next = (next).wrapping_add(length as usize);
        bytes = (bytes).wrapping_sub(length);
        count.prefix_inc();
    }
    if (!((to).is_null())) {
        (*from) = next;
        (*ps) = state;
    }
    return count;
}
static mut internal_4: libcc2rs::LazyStatic<__mbstate_t_struct> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn mbsrtowcs_5(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    return ({
        let _from: *mut *const libc::c_char = from;
        let _bytes: usize = (libc::strlen((*from))).wrapping_add(1_usize);
        mbsnrtowcs_3(
            to,
            _from,
            _bytes,
            size,
            if ((ps).is_null()) {
                (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_6))
                    as *mut __mbstate_t_struct)
            } else {
                ps
            },
        )
    });
}
static mut internal_6: libcc2rs::LazyStatic<__mbstate_t_struct> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn wcsnrtombs_7(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut characters: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    let mut next: *const i32 = (*from);
    let mut count: usize = 0_usize;
    'loop_: while ((characters) > (0_usize)) {
        let mut bytes: [libc::c_char; 8] = [(0 as libc::c_char); 8];
        let mut length: usize = wcrtomb_2(bytes.as_mut_ptr(), (*next), ps);
        if ((length) == (-1_i32 as usize)) {
            if (!((to).is_null())) {
                (*from) = next;
            }
            return (-1_i32 as usize);
        }
        if (!((to).is_null())) {
            if (((count).wrapping_add(length)) > (size)) {
                break;
            }
            {
                let mut __tmp_0 = { (to.offset((count) as isize) as *mut ::libc::c_void) };
                let mut __tmp_1 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
                if (length) != 0 {
                    ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (length))
                }
                (__tmp_0)
            };
        }
        if ((*next) == (0 as i32)) {
            next = std::ptr::null();
            break;
        }
        count = (count).wrapping_add(length);
        next.prefix_inc();
        characters.prefix_dec();
    }
    if (!((to).is_null())) {
        (*from) = next;
    }
    return count;
}
pub unsafe fn wcsrtombs_8(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    return wcsnrtombs_7(to, from, (-1_i32 as usize), size, ps);
}
pub unsafe fn wcscoll_9(mut a: *const i32, mut b: *const i32) -> i32 {
    return libcc2rs::c_api::wcscmp((a), (b));
}
pub unsafe fn wcsxfrm_10(mut to: *mut i32, mut from: *const i32, mut size: usize) -> usize {
    let mut length: usize = libc::wcslen((from));
    if ((length) < (size)) {
        libcc2rs::c_api::wcscpy((to), (from));
    }
    return length;
}
pub unsafe fn getwc_11(mut file: *mut ::libc::FILE) -> u32 {
    return libcc2rs::c_api::fgetwc((file));
}
pub unsafe fn fgetws_12(mut to: *mut i32, mut size: i32, mut file: *mut ::libc::FILE) -> *mut i32 {
    let mut count: i32 = 0;
    'loop_: while ((count) < ((size) - (1))) {
        let mut c: u32 = libcc2rs::c_api::fgetwc((file));
        if ((c) == (4294967295_u32)) {
            if (((count) == (0)) || (libc::ferror((file)) != 0)) {
                return std::ptr::null_mut();
            }
            break;
        }
        (*to.offset((count) as isize)) = (c as i32);
        count.prefix_inc();
        if ((c) == ((10 as i32) as u32)) {
            break;
        }
    }
    if ((size) <= (0)) {
        return std::ptr::null_mut();
    }
    (*to.offset((count) as isize)) = (0 as i32);
    return to;
}
pub unsafe fn __cpp2rust_narrow_13(mut from: *const i32) -> *mut libc::c_char {
    let mut next: *const i32 = from;
    let mut state: __mbstate_t_struct = __mbstate_t_struct {
        __count: 0,
        __value: 0_u32,
    };
    let mut size: usize = wcsrtombs_8(
        std::ptr::null_mut(),
        (&mut next as *mut *const i32),
        0_usize,
        (&mut state as *mut __mbstate_t_struct),
    );
    if ((size) == (-1_i32 as usize)) {
        return std::ptr::null_mut();
    }
    let mut to: *mut libc::c_char =
        ((c_malloc(((size).wrapping_add(1_usize)))) as *mut libc::c_char);
    next = from;
    wcsrtombs_8(
        to,
        (&mut next as *mut *const i32),
        (size).wrapping_add(1_usize),
        (&mut state as *mut __mbstate_t_struct),
    );
    return to;
}
pub unsafe fn vswprintf_14(
    mut to: *mut i32,
    mut size: usize,
    mut format: *const i32,
    mut args: *const VaArg,
) -> i32 {
    let mut narrow: *mut libc::c_char = __cpp2rust_narrow_13(format);
    if ((narrow).is_null()) {
        return -1_i32;
    }
    let mut copy: *const VaArg = ::std::ptr::null();
    copy = args.clone();
    let mut length: i32 = libcc2rs::unsafe_va::vsnprintf(
        (std::ptr::null_mut()),
        (0_usize),
        ((narrow).cast_const()),
        (copy),
    );
    let mut count: i32 = -1_i32;
    if ((length) >= (0)) {
        let mut bytes: *mut libc::c_char =
            ((c_malloc(((length as usize).wrapping_add(1_usize)))) as *mut libc::c_char);
        libcc2rs::unsafe_va::vsnprintf(
            (bytes),
            ((length as usize).wrapping_add(1_usize)),
            ((narrow).cast_const()),
            (args),
        );
        let mut next: *const libc::c_char = (bytes).cast_const();
        let mut state: __mbstate_t_struct = __mbstate_t_struct {
            __count: 0,
            __value: 0_u32,
        };
        count = (mbsrtowcs_5(
            to,
            (&mut next as *mut *const libc::c_char),
            size,
            (&mut state as *mut __mbstate_t_struct),
        ) as i32);
        if (!((next).is_null())) {
            if ((size) > (0_usize)) {
                (*to.offset(((size).wrapping_sub(1_usize)) as isize)) = (0 as i32);
            }
            count = -1_i32;
        }
        c_free((bytes as *mut ::libc::c_void));
    }
    c_free((narrow as *mut ::libc::c_void));
    return count;
}
pub unsafe fn vfwscanf_15(
    mut file: *mut ::libc::FILE,
    mut format: *const i32,
    mut args: *const VaArg,
) -> i32 {
    let mut narrow: *mut libc::c_char = __cpp2rust_narrow_13(format);
    let mut count: i32 = if ((narrow).is_null()) {
        -1_i32
    } else {
        libcc2rs::unsafe_va::vfscanf((file), ((narrow).cast_const()), (args))
    };
    c_free((narrow as *mut ::libc::c_void));
    return count;
}
pub unsafe fn fwscanf_16(
    mut file: *mut ::libc::FILE,
    mut format: *const i32,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    let mut count: i32 = vfwscanf_15(file, format, args);
    return count;
}
pub unsafe fn wcpcpy_17(mut to: *mut i32, mut from: *const i32) -> *mut i32 {
    return libcc2rs::c_api::wcscpy((to), (from)).offset((libc::wcslen((from))) as isize);
}
pub unsafe fn wcwidth_18(mut c: i32) -> i32 {
    return libcc2rs::c_api::wcwidth((c));
}
pub unsafe fn wcswidth_19(mut string: *const i32, mut size: usize) -> i32 {
    let mut width: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while (((i) < (size)) && ((*string.offset((i) as isize)) != (0 as i32))) {
            'for_body: {
                let mut columns: i32 = wcwidth_18((*string.offset((i) as isize)));
                if ((columns) < (0)) {
                    return -1_i32;
                }
                width += columns;
            }
            i.prefix_inc();
        }
    }
    return width;
}
pub unsafe fn print_20(
    mut to: *mut i32,
    mut size: usize,
    mut format: *const i32,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    let mut count: i32 = vswprintf_14(to, size, format, args);
    return count;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::setlocale((6), ((c"C.UTF-8".as_ptr().cast_mut()).cast_const()));
    let mut file: *mut ::libc::FILE = libc::tmpfile();
    libcc2rs::c_api::fputws(
        (([
            102 as i32,
            105 as i32,
            114 as i32,
            115 as i32,
            116 as i32,
            32 as i32,
            233 as i32,
            8364 as i32,
            10 as i32,
            0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const()),
        (file),
    );
    libcc2rs::c_api::fwprintf(
        file as *mut ::libc::FILE,
        ([
            37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 10 as i32,
            0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const() as *const i32,
        (42),
        ([119 as i32, 239 as i32, 100 as i32, 101 as i32, 0 as i32]
            .as_ptr()
            .cast_mut()),
    );
    libc::rewind((file));
    let mut c: u32 = libcc2rs::c_api::fgetwc((file));
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c as i32),
    );
    libcc2rs::c_api::ungetwc((c), (file));
    let mut line: [i32; 32] = [0_i32; 32];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((fgetws_12(line.as_mut_ptr(), 32, file)) == (line.as_mut_ptr())) as i32),
    );
    libc::printf(
        (c"%zu %x %x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::wcslen(((line.as_mut_ptr()).cast_const()))),
        (line[(6) as usize] as u32),
        (line[(7) as usize] as u32),
    );
    let mut number: i32 = 0;
    let mut word: [i32; 16] = [0_i32; 16];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (fwscanf_16(
            file,
            ([
                37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 0 as i32,
            ]
            .as_ptr()
            .cast_mut())
            .cast_const(),
            Box::new([(&mut number as *mut i32).into(), (word.as_mut_ptr()).into()]),
        )),
    );
    libc::printf(
        (c"%d %ls\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (number),
        (word.as_mut_ptr()),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((getwc_11(file)) == ((10 as i32) as u32)) as i32),
        (((getwc_11(file)) == (4294967295_u32)) as i32),
    );
    libc::fclose((file));
    let mut text: [i32; 16] = [0_i32; 16];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (print_20(
            text.as_mut_ptr(),
            16_usize,
            ([
                37 as i32, 108 as i32, 115 as i32, 45 as i32, 37 as i32, 48 as i32, 53 as i32,
                100 as i32, 0 as i32,
            ]
            .as_ptr()
            .cast_mut())
            .cast_const(),
            Box::new([
                ([8364 as i32, 0 as i32].as_ptr().cast_mut()).into(),
                (7).into(),
            ]),
        )),
    );
    libc::printf(
        (c"%ls %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (text.as_mut_ptr()),
        (print_20(
            text.as_mut_ptr(),
            4_usize,
            ([37 as i32, 100 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            Box::new([(123456).into()]),
        )),
    );
    let mut from: *const i32 = ([97 as i32, 8364 as i32, 98 as i32, 0 as i32]
        .as_ptr()
        .cast_mut())
    .cast_const();
    let mut bytes: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    let mut state: __mbstate_t_struct = <__mbstate_t_struct>::default();
    {
        let mut __tmp_2 = { ((&mut state as *mut __mbstate_t_struct) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_2) as *mut u8;
        for offset in 0..(::std::mem::size_of::<__mbstate_t_struct>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_2)
    };
    let mut length: usize = wcsnrtombs_7(
        bytes.as_mut_ptr(),
        (&mut from as *mut *const i32),
        3_usize,
        4_usize,
        (&mut state as *mut __mbstate_t_struct),
    );
    libc::printf(
        (c"%zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (length),
        ((*from) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((wcscoll_9(
            ([97 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            ([98 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
        )) < (0)) as i32),
        (wcswidth_19(
            ([97 as i32, 19968 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            2_usize,
        )),
    );
    let mut copy: [i32; 8] = [0_i32; 8];
    libc::printf(
        (c"%td %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((wcpcpy_17(
            copy.as_mut_ptr(),
            ([97 as i32, 98 as i32, 99 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
        ) as usize)
            .wrapping_sub(copy.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64),
        (wcsxfrm_10(
            copy.as_mut_ptr(),
            ([120 as i32, 121 as i32, 122 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
            8_usize,
        )),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
