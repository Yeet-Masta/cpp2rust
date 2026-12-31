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
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn mbsinit_0(mut ps: *const __mbstate_t) -> i32 {
    return ((((ps).is_null()) || (((*ps).__count) == (0))) as i32);
}
pub unsafe fn mbrtowc_1(
    mut to: *mut i32,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_2);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_2)) as *mut __mbstate_t);
    }
    if (from).is_null() {
        to = std::ptr::null_mut();
        from = c"".as_ptr();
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
                    if !((to).is_null()) {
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
pub unsafe fn wcrtomb_3(mut to: *mut libc::c_char, mut c: i32, mut ps: *mut __mbstate_t) -> usize {
    if !((ps).is_null()) {
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
    }
    if (to).is_null() {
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
pub unsafe fn mbsnrtowcs_4(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut bytes: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_5);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_5)) as *mut __mbstate_t);
    }
    let mut state: __mbstate_t = (*ps);
    let mut next: *const libc::c_char = (*from);
    let mut count: usize = 0_usize;
    'loop_: while ((to).is_null()) || ((count) < (size)) {
        let mut c: i32 = 0_i32;
        let mut length: usize = mbrtowc_1(
            (&mut c as *mut i32),
            next,
            bytes,
            (&mut state as *mut __mbstate_t),
        );
        if ((length) == (-1_i32 as usize)) {
            if !((to).is_null()) {
                (*from) = next;
            }
            return (-1_i32 as usize);
        }
        if ((length) == (-2_i32 as usize)) {
            next = (next).wrapping_add(bytes as usize);
            break;
        }
        if !((to).is_null()) {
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
    if !((to).is_null()) {
        (*from) = next;
        (*ps) = state;
    }
    return count;
}
pub unsafe fn mbsrtowcs_6(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_7);
    return ({
        let _from: *mut *const libc::c_char = from;
        let _bytes: usize = (libc::strlen((*from))).wrapping_add(1_usize);
        mbsnrtowcs_4(
            to,
            _from,
            _bytes,
            size,
            if (ps).is_null() {
                (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_7)) as *mut __mbstate_t)
            } else {
                ps
            },
        )
    });
}
pub unsafe fn wcsnrtombs_8(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut characters: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    let mut next: *const i32 = (*from);
    let mut count: usize = 0_usize;
    'loop_: while ((characters) > (0_usize)) {
        let mut bytes: [libc::c_char; 8] = [(0 as libc::c_char); 8];
        let mut length: usize = wcrtomb_3(bytes.as_mut_ptr(), (*next), ps);
        if ((length) == (-1_i32 as usize)) {
            if !((to).is_null()) {
                (*from) = next;
            }
            return (-1_i32 as usize);
        }
        if !((to).is_null()) {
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
    if !((to).is_null()) {
        (*from) = next;
    }
    return count;
}
pub unsafe fn wcsrtombs_9(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    return wcsnrtombs_8(to, from, (-1_i32 as usize), size, ps);
}
pub unsafe fn wcstok_10(
    mut string: *mut i32,
    mut delimiters: *const i32,
    mut next: *mut *mut i32,
) -> *mut i32 {
    if (string).is_null() {
        string = (*next);
    }
    if (string).is_null() {
        return std::ptr::null_mut();
    }
    string = (string)
        .wrapping_add(libcc2rs::c_api::wcsspn(((string).cast_const()), (delimiters)) as usize);
    if ((*string) == (0 as i32)) {
        (*next) = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut end: *mut i32 =
        string.offset((libcc2rs::c_api::wcscspn(((string).cast_const()), (delimiters))) as isize);
    if ((*end) == (0 as i32)) {
        (*next) = std::ptr::null_mut();
    } else {
        (*end) = (0 as i32);
        (*next) = end.offset((1) as isize);
    }
    return string;
}
pub unsafe fn wcstold_11(mut string: *const i32, mut end: *mut *mut i32) -> f64 {
    return libcc2rs::c_api::wcstod((string), (end));
}
pub unsafe fn __cpp2rust_narrow_12(mut from: *const i32) -> *mut libc::c_char {
    let mut next: *const i32 = from;
    let mut state: __mbstate_t = __mbstate_t {
        __count: 0,
        __value: 0_u32,
    };
    let mut size: usize = wcsrtombs_9(
        std::ptr::null_mut(),
        (&mut next as *mut *const i32),
        0_usize,
        (&mut state as *mut __mbstate_t),
    );
    if ((size) == (-1_i32 as usize)) {
        return std::ptr::null_mut();
    }
    let mut to: *mut libc::c_char =
        ((c_malloc(((size).wrapping_add(1_usize)))) as *mut libc::c_char);
    next = from;
    wcsrtombs_9(
        to,
        (&mut next as *mut *const i32),
        (size).wrapping_add(1_usize),
        (&mut state as *mut __mbstate_t),
    );
    return to;
}
pub unsafe fn wcsftime_13(
    mut to: *mut i32,
    mut size: usize,
    mut format: *const i32,
    mut time: *const ::libc::tm,
) -> usize {
    let mut narrow: *mut libc::c_char = __cpp2rust_narrow_12(format);
    if (narrow).is_null() {
        return 0_usize;
    }
    let mut bytes: *mut libc::c_char =
        ((c_malloc((((size).wrapping_mul(4_usize)).wrapping_add(1_usize)))) as *mut libc::c_char);
    let mut length: usize = 0_usize;
    if ((libc::strftime(
        (bytes),
        (((size).wrapping_mul(4_usize)).wrapping_add(1_usize)),
        ((narrow).cast_const()),
        (time),
    )) != (0_usize))
    {
        let mut next: *const libc::c_char = (bytes).cast_const();
        let mut state: __mbstate_t = __mbstate_t {
            __count: 0,
            __value: 0_u32,
        };
        length = mbsrtowcs_6(
            to,
            (&mut next as *mut *const libc::c_char),
            size,
            (&mut state as *mut __mbstate_t),
        );
        if !((next).is_null()) {
            length = 0_usize;
        }
    }
    c_free((bytes as *mut ::libc::c_void));
    c_free((narrow as *mut ::libc::c_void));
    return length;
}
pub unsafe fn vswscanf_14(
    mut string: *const i32,
    mut format: *const i32,
    mut args: *const VaArg,
) -> i32 {
    let mut bytes: *mut libc::c_char = __cpp2rust_narrow_12(string);
    let mut narrow: *mut libc::c_char = __cpp2rust_narrow_12(format);
    let mut count: i32 = if ((bytes).is_null()) || ((narrow).is_null()) {
        -1_i32
    } else {
        libcc2rs::unsafe_va::vsscanf(((bytes).cast_const()), ((narrow).cast_const()), (args))
    };
    c_free((bytes as *mut ::libc::c_void));
    c_free((narrow as *mut ::libc::c_void));
    return count;
}
pub unsafe fn swscanf_15(
    mut string: *const i32,
    mut format: *const i32,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    let mut count: i32 = vswscanf_14(string, format, args);
    return count;
}
pub unsafe fn wcsnlen_16(mut string: *const i32, mut size: usize) -> usize {
    let mut length: usize = 0_usize;
    'loop_: while ((length) < (size)) && ((*string.offset((length) as isize)) != (0 as i32)) {
        length.prefix_inc();
    }
    return length;
}
pub unsafe fn wcsncasecmp_17(mut a: *const i32, mut b: *const i32, mut size: usize) -> i32 {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut x: i32 =
                    ((libcc2rs::ctype::towlower(((*a.offset((i) as isize)) as u32))) as i32);
                let mut y: i32 =
                    ((libcc2rs::ctype::towlower(((*b.offset((i) as isize)) as u32))) as i32);
                if ((x) != (y)) {
                    return if ((x) < (y)) { -1_i32 } else { 1 };
                }
                if ((x) == (0)) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn wcscasecmp_18(mut a: *const i32, mut b: *const i32) -> i32 {
    return wcsncasecmp_17(a, b, (-1_i32 as usize));
}
pub unsafe fn wcsncat_19(mut to: *mut i32, mut from: *const i32, mut size: usize) -> *mut i32 {
    let mut end: *mut i32 = to.offset((libc::wcslen(((to).cast_const()))) as isize);
    'loop_: while ((size) > (0_usize)) && ((*from) != (0 as i32)) {
        (*end) = (*from);
        end.prefix_inc();
        from.prefix_inc();
        size.prefix_dec();
    }
    (*end) = (0 as i32);
    return to;
}
pub unsafe fn wcwidth_20(mut c: i32) -> i32 {
    return libcc2rs::c_api::wcwidth((c));
}
static mut internal_2: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_5: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_7: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
pub unsafe fn mbrtoc32_21(
    mut to: *mut u32,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_22);
    let mut c: i32 = 0_i32;
    let mut length: usize = mbrtowc_1(
        (&mut c as *mut i32),
        from,
        size,
        if (ps).is_null() {
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_22)) as *mut __mbstate_t)
        } else {
            ps
        },
    );
    if (!((to).is_null())) && (!((from).is_null())) && ((length) <= (size)) {
        (*to) = (c as u32);
    }
    return length;
}
pub unsafe fn c32rtomb_23(
    mut to: *mut libc::c_char,
    mut c: u32,
    mut ps: *mut __mbstate_t,
) -> usize {
    return wcrtomb_3(to, (c as i32), ps);
}
pub unsafe fn mbrtoc16_24(
    mut to: *mut u16,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_25);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_25)) as *mut __mbstate_t);
    }
    if (from).is_null() {
        to = std::ptr::null_mut();
        from = c"".as_ptr();
        size = 1_usize;
    }
    if (((*ps).__count) < (0)) {
        if !((to).is_null()) {
            (*to) = ((*ps).__value as u16);
        }
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
        return (-3_i32 as usize);
    }
    let mut c: i32 = 0_i32;
    let mut length: usize = mbrtowc_1((&mut c as *mut i32), from, size, ps);
    if ((length) > (size)) {
        return length;
    }
    let mut unit: u32 = (c as u32);
    if ((unit) > (65535_u32)) {
        (*ps).__count = -1_i32;
        (*ps).__value = (56320_u32).wrapping_add(((unit) & (1023_u32)));
        unit = (55232_u32).wrapping_add(((unit) >> (10)));
    }
    if !((to).is_null()) {
        (*to) = (unit as u16);
    }
    return length;
}
pub unsafe fn c16rtomb_26(
    mut to: *mut libc::c_char,
    mut c: u16,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_27);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_27)) as *mut __mbstate_t);
    }
    if (to).is_null() {
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
        return 1_usize;
    }
    let mut unit: u32 = (c as u32);
    if (((*ps).__count) != (0)) {
        if ((unit) < (56320_u32)) || ((unit) > (57343_u32)) {
            return wcrtomb_3(to, 55296_i32, std::ptr::null_mut());
        }
        unit = ((65536_u32).wrapping_add(((((*ps).__value).wrapping_sub(55296_u32)) << (10))))
            .wrapping_add(((unit).wrapping_sub(56320_u32)));
    } else if ((unit) >= (55296_u32)) && ((unit) <= (56319_u32)) {
        (*ps).__count = 1;
        (*ps).__value = unit;
        return 0_usize;
    }
    return wcrtomb_3(to, (unit as i32), ps);
}
pub unsafe fn mbrtoc8_28(
    mut to: *mut u8,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t,
) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_29);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_29)) as *mut __mbstate_t);
    }
    if (from).is_null() {
        to = std::ptr::null_mut();
        from = c"".as_ptr();
        size = 1_usize;
    }
    if (((*ps).__count) < (0)) {
        if !((to).is_null()) {
            (*to) = ((((*ps).__value) & (255_u32)) as u8);
        }
        (*ps).__value >>= 8;
        (*ps).__count.prefix_inc();
        return (-3_i32 as usize);
    }
    let mut c: i32 = 0_i32;
    let mut length: usize = mbrtowc_1((&mut c as *mut i32), from, size, ps);
    if ((length) > (size)) {
        return length;
    }
    let mut unit: u32 = (c as u32);
    if ((unit) >= (128_u32)) {
        let mut more: i32 = if ((unit) < (2048_u32)) {
            1
        } else {
            if ((unit) < (65536_u32)) { 2 } else { 3 }
        };
        let mut rest: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (more)) {
                'for_body: {
                    rest = ((((rest) << (8)) | (128_u32)) | ((unit) & (63_u32)));
                    unit >>= 6;
                }
                i.prefix_inc();
            }
        }
        (*ps).__count = -more;
        (*ps).__value = rest;
        unit |= (if ((more) == (1)) {
            192
        } else {
            if ((more) == (2)) { 224 } else { 240 }
        } as u32);
    }
    if !((to).is_null()) {
        (*to) = (unit as u8);
    }
    return length;
}
pub unsafe fn c8rtomb_30(mut to: *mut libc::c_char, mut c: u8, mut ps: *mut __mbstate_t) -> usize {
    libcc2rs::LazyStatic::get(&raw mut internal_31);
    if (ps).is_null() {
        ps = (&raw mut (*libcc2rs::LazyStatic::get(&raw mut internal_31)) as *mut __mbstate_t);
    }
    if (to).is_null() {
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
        return 1_usize;
    }
    let mut unit: u32 = (c as u32);
    let mut missing: i32 = (*ps).__count;
    if ((missing) > (0)) {
        let mut value: u32 = ((((*ps).__value) << (6)) | ((unit) & (63_u32)));
        if (((unit) & (192_u32)) != (128_u32))
            || (((missing) == (2))
                && (((*ps).__value) < (16_u32))
                && (((value) < (32_u32)) || (((value) >> (5)) == (27_u32))))
            || (((missing) == (3)) && (((value) < (16_u32)) || ((value) > (271_u32))))
        {
            return wcrtomb_3(to, 55296_i32, std::ptr::null_mut());
        }
        (*ps).__value = value;
        (*ps).__count = ((missing) - (1));
        if ((missing) > (1)) {
            return 0_usize;
        }
        return wcrtomb_3(to, (value as i32), ps);
    }
    if ((unit) < (128_u32)) {
        return wcrtomb_3(to, (unit as i32), ps);
    }
    if ((unit) < (194_u32)) || ((unit) > (244_u32)) {
        return wcrtomb_3(to, 55296_i32, std::ptr::null_mut());
    }
    (*ps).__count = if ((unit) < (224_u32)) {
        1
    } else {
        if ((unit) < (240_u32)) { 2 } else { 3 }
    };
    (*ps).__value = ((unit) & ((63_u32) >> ((*ps).__count)));
    return 0_usize;
}
static mut internal_22: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_25: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_27: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_29: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
static mut internal_31: libcc2rs::LazyStatic<__mbstate_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <__mbstate_t>::default() });
pub unsafe fn show_32(mut what: *const libc::c_char, mut n: usize, mut v: u32) {
    libc::printf(
        c"%s %ld %x\n".as_ptr() as *const libc::c_char,
        (what),
        (n as i64),
        (v),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((!((libc::setlocale((6), (c"C.UTF-8".as_ptr()))).is_null())) as i32),
    );
    let mut s: *const libc::c_char = c"a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80".as_ptr();
    let mut left: usize = (libc::strlen((s))).wrapping_add(1_usize);
    let mut st: __mbstate_t = <__mbstate_t>::default();
    let mut p: *const libc::c_char = s;
    'loop_: while true {
        let mut c: u32 = 0_u32;
        let mut n: usize =
            mbrtoc32_21((&mut c as *mut u32), p, left, (&mut st as *mut __mbstate_t));
        show_32(c"c32".as_ptr(), n, c);
        if ((n) == (0_usize)) {
            break;
        }
        p = (p).wrapping_add(n as usize);
        left = (left).wrapping_sub(n);
    }
    p = s;
    left = (libc::strlen((s))).wrapping_add(1_usize);
    'loop_: while true {
        let mut c: u16 = 0_u16;
        let mut n: usize =
            mbrtoc16_24((&mut c as *mut u16), p, left, (&mut st as *mut __mbstate_t));
        show_32(c"c16".as_ptr(), n, (c as u32));
        if ((n) == (0_usize)) {
            break;
        }
        if ((n) != (-3_i32 as usize)) {
            p = (p).wrapping_add(n as usize);
            left = (left).wrapping_sub(n);
        }
    }
    p = s;
    left = (libc::strlen((s))).wrapping_add(1_usize);
    'loop_: while true {
        let mut c: u8 = 0_u8;
        let mut n: usize = mbrtoc8_28((&mut c as *mut u8), p, left, (&mut st as *mut __mbstate_t));
        show_32(c"c8".as_ptr(), n, (c as u32));
        if ((n) == (0_usize)) {
            break;
        }
        if ((n) != (-3_i32 as usize)) {
            p = (p).wrapping_add(n as usize);
            left = (left).wrapping_sub(n);
        }
    }
    let mut out: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut n: usize = c32rtomb_23(
        out.as_mut_ptr(),
        (8364 as u32),
        (&mut st as *mut __mbstate_t),
    );
    libc::printf(
        c"%zu %02x%02x%02x\n".as_ptr() as *const libc::c_char,
        (n),
        ((out[(0) as usize] as u8) as i32),
        ((out[(1) as usize] as u8) as i32),
        ((out[(2) as usize] as u8) as i32),
    );
    n = c16rtomb_26(out.as_mut_ptr(), 55357_u16, (&mut st as *mut __mbstate_t));
    let mut n2: usize = c16rtomb_26(out.as_mut_ptr(), 56832_u16, (&mut st as *mut __mbstate_t));
    libc::printf(
        c"%zu %zu %02x%02x\n".as_ptr() as *const libc::c_char,
        (n),
        (n2),
        ((out[(0) as usize] as u8) as i32),
        ((out[(3) as usize] as u8) as i32),
    );
    {
        let mut __begin1: *const u8 = [
            226 as u8, 130 as u8, 172 as u8, 240 as u8, 159 as u8, 152 as u8, 128 as u8, 122 as u8,
            0 as u8,
        ]
        .as_ptr();
        let mut __end1: *const u8 = [
            226 as u8, 130 as u8, 172 as u8, 240 as u8, 159 as u8, 152 as u8, 128 as u8, 122 as u8,
            0 as u8,
        ]
        .as_ptr()
        .offset((9_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: u8 = (*__begin1);
            n = c8rtomb_30(out.as_mut_ptr(), c, (&mut st as *mut __mbstate_t));
            libc::printf(c"%zu ".as_ptr() as *const libc::c_char, (n));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut w: i32 = 0_i32;
    n = mbrtowc_1(
        (&mut w as *mut i32),
        c"\xe2\x82".as_ptr(),
        2_usize,
        (&mut st as *mut __mbstate_t),
    );
    show_32(
        c"part".as_ptr(),
        n,
        (mbsinit_0((&mut st as *mut __mbstate_t).cast_const()) as u32),
    );
    n = mbrtowc_1(
        (&mut w as *mut i32),
        c"\xac".as_ptr(),
        1_usize,
        (&mut st as *mut __mbstate_t),
    );
    show_32(c"rest".as_ptr(), n, (w as u32));
    n = mbrtowc_1(
        (&mut w as *mut i32),
        c"\xff".as_ptr(),
        1_usize,
        (&mut st as *mut __mbstate_t),
    );
    show_32(c"bad".as_ptr(), n, 0_u32);
    {
        let mut __tmp_2 = { ((&mut st as *mut __mbstate_t) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_2) as *mut u8;
        for offset in 0..(::std::mem::size_of::<__mbstate_t>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_2)
    };
    let mut ws: [i32; 16] = [0_i32; 16];
    let mut from: *const libc::c_char = s;
    n = mbsrtowcs_6(
        ws.as_mut_ptr(),
        (&mut from as *mut *const libc::c_char),
        16_usize,
        (&mut st as *mut __mbstate_t),
    );
    libc::printf(
        c"%zu %d %ls\n".as_ptr() as *const libc::c_char,
        (n),
        (((from).is_null()) as i32),
        (ws.as_mut_ptr()),
    );
    let mut wf: *const i32 = (ws.as_mut_ptr()).cast_const();
    let mut back: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    n = wcsrtombs_9(
        back.as_mut_ptr(),
        (&mut wf as *mut *const i32),
        32_usize,
        (&mut st as *mut __mbstate_t),
    );
    libc::printf(
        c"%zu %d %d\n".as_ptr() as *const libc::c_char,
        (n),
        (((wf).is_null()) as i32),
        (libc::strcmp(((back.as_mut_ptr()).cast_const()), (s))),
    );
    let mut text: [i32; 16] = [
        111 as i32, 110 as i32, 101 as i32, 44 as i32, 32 as i32, 116 as i32, 119 as i32,
        111 as i32, 44 as i32, 44 as i32, 116 as i32, 104 as i32, 114 as i32, 101 as i32,
        101 as i32, 0 as i32,
    ];
    let mut save: *mut i32 = std::ptr::null_mut();
    {
        let mut t: *mut i32 = wcstok_10(
            text.as_mut_ptr(),
            [44 as i32, 32 as i32, 0 as i32].as_ptr(),
            (&mut save as *mut *mut i32),
        );
        'loop_: while !(t).is_null() {
            'for_body: {
                libc::printf(c"[%ls]".as_ptr() as *const libc::c_char, (t));
            }
            t = wcstok_10(
                std::ptr::null_mut(),
                [44 as i32, 32 as i32, 0 as i32].as_ptr(),
                (&mut save as *mut *mut i32),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut a: i32 = 0;
    let mut f: f32 = 0_f32;
    let mut word: [i32; 16] = [0_i32; 16];
    libc::printf(
        c"%d".as_ptr() as *const libc::c_char,
        (swscanf_15(
            [
                49 as i32, 50 as i32, 32 as i32, 51 as i32, 46 as i32, 53 as i32, 32 as i32,
                119 as i32, 111 as i32, 114 as i32, 100 as i32, 0 as i32,
            ]
            .as_ptr(),
            [
                37 as i32, 100 as i32, 32 as i32, 37 as i32, 102 as i32, 32 as i32, 37 as i32,
                108 as i32, 115 as i32, 0 as i32,
            ]
            .as_ptr(),
            Box::new([
                (&mut a as *mut i32).into(),
                (&mut f as *mut f32).into(),
                (word.as_mut_ptr()).into(),
            ]),
        )),
    );
    libc::printf(
        c" %d %.1f %ls\n".as_ptr() as *const libc::c_char,
        (a),
        (f as f64),
        (word.as_mut_ptr()),
    );
    let mut tm: ::libc::tm = std::mem::zeroed();
    tm.tm_year = 120;
    tm.tm_mon = 1;
    tm.tm_mday = 3;
    let mut date: [i32; 32] = [0_i32; 32];
    n = wcsftime_13(
        date.as_mut_ptr(),
        32_usize,
        [
            37 as i32, 89 as i32, 45 as i32, 37 as i32, 109 as i32, 45 as i32, 37 as i32,
            100 as i32, 0 as i32,
        ]
        .as_ptr(),
        (&mut tm as *mut ::libc::tm).cast_const(),
    );
    libc::printf(
        c"%zu %ls\n".as_ptr() as *const libc::c_char,
        (n),
        (date.as_mut_ptr()),
    );
    libc::printf(
        c"%d %zu %d\n".as_ptr() as *const libc::c_char,
        (wcscasecmp_18(
            [
                72 as i32, 101 as i32, 76 as i32, 76 as i32, 111 as i32, 0 as i32,
            ]
            .as_ptr(),
            [
                104 as i32, 69 as i32, 108 as i32, 108 as i32, 79 as i32, 0 as i32,
            ]
            .as_ptr(),
        )),
        (wcsnlen_16(
            [
                97 as i32, 98 as i32, 99 as i32, 100 as i32, 101 as i32, 102 as i32, 0 as i32,
            ]
            .as_ptr(),
            3_usize,
        )),
        (wcwidth_20((19968 as i32))),
    );
    let mut cat: [i32; 16] = [
        97 as i32, 98 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32,
        0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32,
    ];
    wcsncat_19(
        cat.as_mut_ptr(),
        [99 as i32, 100 as i32, 101 as i32, 102 as i32, 0 as i32].as_ptr(),
        2_usize,
    );
    libcc2rs::unsafe_va::vprintf(
        c"%ls %.2Lf\n".as_ptr() as *const libc::c_char,
        [
            (cat.as_mut_ptr()).into(),
            (wcstold_11(
                [
                    50 as i32, 46 as i32, 50 as i32, 53 as i32, 120 as i32, 0 as i32,
                ]
                .as_ptr(),
                std::ptr::null_mut(),
            ))
            .into(),
        ]
        .as_ptr(),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
