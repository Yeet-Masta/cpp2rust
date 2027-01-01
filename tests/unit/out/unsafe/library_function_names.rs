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
pub struct imaxdiv_t {
    pub quot: i64,
    pub rem: i64,
}
pub unsafe fn __cpp2rust_imaxdiv_0(mut a: i64, mut b: i64) -> imaxdiv_t {
    let mut result: imaxdiv_t = <imaxdiv_t>::default();
    result.quot = (a) / (b);
    result.rem = (a) % (b);
    return result;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const u16,
    pub __ctype_tolower: *const i32,
    pub __ctype_toupper: *const i32,
    pub __names: [*const libc::c_char; 13],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t_struct {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rpcent {
    pub r_name: *mut libc::c_char,
    pub r_aliases: *mut *mut libc::c_char,
    pub r_number: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct netent {
    pub n_name: *mut libc::c_char,
    pub n_aliases: *mut *mut libc::c_char,
    pub n_addrtype: i32,
    pub n_net: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct hostent {
    pub h_name: *mut libc::c_char,
    pub h_aliases: *mut *mut libc::c_char,
    pub h_addrtype: i32,
    pub h_length: i32,
    pub h_addr_list: *mut *mut libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct servent {
    pub s_name: *mut libc::c_char,
    pub s_aliases: *mut *mut libc::c_char,
    pub s_port: i32,
    pub s_proto: *mut libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct protoent {
    pub p_name: *mut libc::c_char,
    pub p_aliases: *mut *mut libc::c_char,
    pub p_proto: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_hash_entry {
    pub is_used: i32,
    pub entry: libcc2rs::Entry,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct hsearch_data {
    pub table: *mut __cpp2rust_hash_entry,
    pub size: u32,
    pub filled: u32,
}
pub unsafe fn hcreate_r_1(mut count: usize, mut table: *mut hsearch_data) -> i32 {
    if (table).is_null() {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return 0;
    }
    if !(((*table).table).is_null()) {
        return 0;
    }
    if (count) < (3_usize) {
        count = 3_usize;
    }
    count |= 1_usize;
    'loop_: while true {
        'for_body: {
            let mut divisor: usize = 3_usize;
            'loop_: while (((divisor).wrapping_mul(divisor)) <= (count))
                && (((count).wrapping_rem(divisor)) != (0_usize))
            {
                divisor = (divisor).wrapping_add(2_usize);
            }
            if ((divisor).wrapping_mul(divisor)) > (count) {
                break 'loop_;
            }
        }
        count = (count).wrapping_add(2_usize);
    }
    if (count) > (4294967295_usize) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOMEM;
        return 0;
    }
    (*table).table = (c_calloc(count, ::std::mem::size_of::<__cpp2rust_hash_entry>()))
        as *mut __cpp2rust_hash_entry;
    if ((*table).table).is_null() {
        return 0;
    }
    (*table).size = count as u32;
    (*table).filled = 0_u32;
    return 1;
}
pub unsafe fn hdestroy_r_2(mut table: *mut hsearch_data) {
    if (table).is_null() {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return;
    }
    c_free((*table).table as *mut ::libc::c_void);
    (*table).table = std::ptr::null_mut();
}
pub unsafe fn hsearch_r_3(
    mut item: libcc2rs::Entry,
    mut action: u32,
    mut result: *mut *mut libcc2rs::Entry,
    mut table: *mut hsearch_data,
) -> i32 {
    let mut hash: u32 = 0_u32;
    {
        let mut c: *const libc::c_char = (item.key).cast_const();
        'loop_: while ((*c) as i32) != (0) {
            'for_body: {
                hash = ((hash).wrapping_mul(31_u32)).wrapping_add(((*c) as u8) as u32);
            }
            c.prefix_inc();
        }
    }
    let mut index: u32 = (hash).wrapping_rem((*table).size);
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i) < ((*table).size) {
            'for_body: {
                let mut entry: *mut __cpp2rust_hash_entry =
                    &mut (*(*table).table.offset((index) as isize)) as *mut __cpp2rust_hash_entry;
                if !((*entry).is_used != 0) {
                    break 'loop_;
                }
                if (libc::strcmp(((*entry).entry.key).cast_const(), (item.key).cast_const())) == (0)
                {
                    (*result) = &mut (*entry).entry as *mut libcc2rs::Entry;
                    return 1;
                }
                index = if ((index).wrapping_add(1_u32)) == ((*table).size) {
                    0_u32
                } else {
                    (index).wrapping_add(1_u32)
                };
            }
            i.prefix_inc();
        }
    }
    (*result) = std::ptr::null_mut();
    if (action) != ((1_i32) as u32) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ESRCH;
        return 0;
    }
    if ((*table).filled) == ((*table).size) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOMEM;
        return 0;
    }
    (*table).filled.prefix_inc();
    (*(*table).table.offset((index) as isize)).is_used = 1;
    (*(*table).table.offset((index) as isize)).entry = item;
    (*result) = &mut (*(*table).table.offset((index) as isize)).entry as *mut libcc2rs::Entry;
    return 1;
}
pub unsafe fn strptime_l_4(
    mut string: *const libc::c_char,
    mut format: *const libc::c_char,
    mut time: *mut ::libc::tm,
    mut locale: *mut __locale_struct,
) -> *mut libc::c_char {
    let mut old: *mut __locale_struct = uselocale_foreign(locale);
    let mut end: *mut libc::c_char = libc::strptime(string, format, time);
    uselocale_foreign(old);
    return end;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}
pub unsafe fn __cpp2rust_blocks_5(mut size: u64) -> i64 {
    return if (size) == (-1_i32 as u64) {
        9223372036854775807_i64
    } else {
        ((size).wrapping_div(512_u64)) as i64
    };
}
pub unsafe fn ulimit_6(mut command: i32, __args: Box<[VaArg]>) -> i64 {
    let mut limit: rlimit = <rlimit>::default();
    if (command) == (1_i32) {
        return if (getrlimit_foreign(1_u32, &mut limit as *mut rlimit)) != (0) {
            -1_i32 as i64
        } else {
            __cpp2rust_blocks_5(limit.rlim_cur)
        };
    }
    if (command) == (4_i32) {
        return libc::sysconf(4_i32);
    }
    if (command) != (2_i32) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32 as i64;
    }
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    let mut blocks: i64 = args.arg::<i64>();
    limit.rlim_cur = if (blocks as u64) > (((-1_i32 as u64) as u64).wrapping_div(512_u64)) {
        -1_i32 as u64
    } else {
        (blocks as u64).wrapping_mul(512_u64)
    };
    limit.rlim_max = limit.rlim_cur;
    return if (setrlimit_foreign(1_u32, (&raw mut limit as *mut rlimit).cast_const())) != (0) {
        -1_i32 as i64
    } else {
        blocks
    };
}
pub unsafe fn mbrtowc_7(
    mut to: *mut i32,
    mut from: *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if (ps).is_null() {
        ps = &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut internal_8))
            as *mut __mbstate_t_struct;
    }
    if (from).is_null() {
        to = std::ptr::null_mut();
        from = (c"".as_ptr().cast_mut()).cast_const();
        size = 1_usize;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (size) {
            'for_body: {
                (*ps).__value |=
                    (((*from.offset((i) as isize)) as u8) as u32) << ((8) * ((*ps).__count));
                (*ps).__count.prefix_inc();
                let mut c: i32 = libcc2rs::decode_character((*ps).__value, (*ps).__count);
                if (c) != (-2_i32) {
                    (*ps).__count = 0;
                    (*ps).__value = 0_u32;
                    if (c) == (-1_i32) {
                        return -1_i32 as usize;
                    }
                    if !((to).is_null()) {
                        (*to) = c;
                    }
                    return if (c) == (0) {
                        0_usize
                    } else {
                        (i).wrapping_add(1_usize)
                    };
                }
            }
            i.prefix_inc();
        }
    }
    return -2_i32 as usize;
}
static mut internal_8: std::cell::LazyCell<__mbstate_t_struct> =
    std::cell::LazyCell::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn wcrtomb_9(
    mut to: *mut libc::c_char,
    mut c: i32,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if !((ps).is_null()) {
        (*ps).__count = 0;
        (*ps).__value = 0_u32;
    }
    if (to).is_null() {
        return 1_usize;
    }
    let mut bytes: i64 = libcc2rs::encode_character(c);
    if (bytes) < (0_i64) {
        return -1_i32 as usize;
    }
    let mut count: usize = ((bytes) >> (32)) as usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (count) {
            'for_body: {
                (*to.offset((i) as isize)) =
                    (((bytes) >> ((8_usize).wrapping_mul(i))) & (255_i64)) as libc::c_char;
            }
            i.prefix_inc();
        }
    }
    return count;
}
pub unsafe fn mbsnrtowcs_10(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut bytes: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    if (ps).is_null() {
        ps = &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut internal_11))
            as *mut __mbstate_t_struct;
    }
    let mut state: __mbstate_t_struct = *ps;
    let mut next: *const libc::c_char = *from;
    let mut count: usize = 0_usize;
    'loop_: while ((to).is_null()) || ((count) < (size)) {
        let mut c: i32 = 0;
        let mut length: usize = mbrtowc_7(
            &mut c as *mut i32,
            next,
            bytes,
            &mut state as *mut __mbstate_t_struct,
        );
        if (length) == (-1_i32 as usize) {
            if !((to).is_null()) {
                (*from) = next;
            }
            return -1_i32 as usize;
        }
        if (length) == (-2_i32 as usize) {
            next = (next).wrapping_add(bytes as usize);
            break;
        }
        if !((to).is_null()) {
            (*to.offset((count) as isize)) = c;
        }
        if (length) == (0_usize) {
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
static mut internal_11: std::cell::LazyCell<__mbstate_t_struct> =
    std::cell::LazyCell::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn mbsrtowcs_12(
    mut to: *mut i32,
    mut from: *mut *const libc::c_char,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    return {
        let _from: *mut *const libc::c_char = from;
        let _bytes: usize = (libc::strlen(*from)).wrapping_add(1_usize);
        mbsnrtowcs_10(
            to,
            _from,
            _bytes,
            size,
            if (ps).is_null() {
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut internal_13))
                    as *mut __mbstate_t_struct
            } else {
                ps
            },
        )
    };
}
static mut internal_13: std::cell::LazyCell<__mbstate_t_struct> =
    std::cell::LazyCell::new(|| unsafe { <__mbstate_t_struct>::default() });
pub unsafe fn wcsnrtombs_14(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut characters: usize,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    let mut next: *const i32 = *from;
    let mut count: usize = 0_usize;
    'loop_: while (characters) > (0_usize) {
        let mut bytes: [libc::c_char; 8] = [0 as libc::c_char; 8];
        let mut length: usize = wcrtomb_9(bytes.as_mut_ptr(), *next, ps);
        if (length) == (-1_i32 as usize) {
            if !((to).is_null()) {
                (*from) = next;
            }
            return -1_i32 as usize;
        }
        if !((to).is_null()) {
            if ((count).wrapping_add(length)) > (size) {
                break;
            }
            {
                let mut __tmp_0 = { to.offset((count) as isize) as *mut ::libc::c_void };
                let mut __tmp_1 = { bytes.as_mut_ptr() as *const ::libc::c_void };
                if (length) != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, length)
                }
                (__tmp_0)
            };
        }
        if (*next) == (0 as i32) {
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
pub unsafe fn wcsrtombs_15(
    mut to: *mut libc::c_char,
    mut from: *mut *const i32,
    mut size: usize,
    mut ps: *mut __mbstate_t_struct,
) -> usize {
    return wcsnrtombs_14(to, from, -1_i32 as usize, size, ps);
}
pub unsafe fn wcschrnul_16(mut string: *const i32, mut c: i32) -> *mut i32 {
    'loop_: while ((*string) != (0)) && ((*string) != (c)) {
        string.prefix_inc();
    }
    return string as *mut i32;
}
pub unsafe fn wcstol_l_17(
    mut string: *const i32,
    mut end: *mut *mut i32,
    mut base: i32,
    mut locale: *mut __locale_struct,
) -> i64 {
    let mut old: *mut __locale_struct = uselocale_foreign(locale);
    let mut result: i64 = libcc2rs::c_api::wcstol(string, end, base);
    uselocale_foreign(old);
    return result;
}
pub unsafe fn wcstoul_l_18(
    mut string: *const i32,
    mut end: *mut *mut i32,
    mut base: i32,
    mut locale: *mut __locale_struct,
) -> u64 {
    let mut old: *mut __locale_struct = uselocale_foreign(locale);
    let mut result: u64 = libcc2rs::c_api::wcstoul(string, end, base);
    uselocale_foreign(old);
    return result;
}
pub unsafe fn wcstod_l_19(
    mut string: *const i32,
    mut end: *mut *mut i32,
    mut locale: *mut __locale_struct,
) -> f64 {
    let mut old: *mut __locale_struct = uselocale_foreign(locale);
    let mut result: f64 = libcc2rs::c_api::wcstod(string, end);
    uselocale_foreign(old);
    return result;
}
pub unsafe fn __cpp2rust_narrow_20(mut from: *const i32) -> *mut libc::c_char {
    let mut next: *const i32 = from;
    let mut state: __mbstate_t_struct = __mbstate_t_struct {
        __count: 0,
        __value: 0_u32,
    };
    let mut size: usize = wcsrtombs_15(
        std::ptr::null_mut(),
        &mut next as *mut *const i32,
        0_usize,
        &mut state as *mut __mbstate_t_struct,
    );
    if (size) == (-1_i32 as usize) {
        return std::ptr::null_mut();
    }
    let mut to: *mut libc::c_char = (c_malloc((size).wrapping_add(1_usize))) as *mut libc::c_char;
    next = from;
    wcsrtombs_15(
        to,
        &mut next as *mut *const i32,
        (size).wrapping_add(1_usize),
        &mut state as *mut __mbstate_t_struct,
    );
    return to;
}
pub unsafe fn wcsftime_21(
    mut to: *mut i32,
    mut size: usize,
    mut format: *const i32,
    mut time: *const ::libc::tm,
) -> usize {
    let mut narrow: *mut libc::c_char = __cpp2rust_narrow_20(format);
    if (narrow).is_null() {
        return 0_usize;
    }
    let mut bytes: *mut libc::c_char =
        (c_malloc(((size).wrapping_mul(4_usize)).wrapping_add(1_usize))) as *mut libc::c_char;
    let mut length: usize = 0_usize;
    if (libc::strftime(
        bytes,
        ((size).wrapping_mul(4_usize)).wrapping_add(1_usize),
        (narrow).cast_const(),
        time,
    )) != (0_usize)
    {
        let mut next: *const libc::c_char = (bytes).cast_const();
        let mut state: __mbstate_t_struct = __mbstate_t_struct {
            __count: 0,
            __value: 0_u32,
        };
        length = mbsrtowcs_12(
            to,
            &mut next as *mut *const libc::c_char,
            size,
            &mut state as *mut __mbstate_t_struct,
        );
        if !((next).is_null()) {
            length = 0_usize;
        }
    }
    c_free(bytes as *mut ::libc::c_void);
    c_free(narrow as *mut ::libc::c_void);
    return length;
}
pub unsafe fn wcsftime_l_22(
    mut to: *mut i32,
    mut size: usize,
    mut format: *const i32,
    mut time: *const ::libc::tm,
    mut locale: *mut __locale_struct,
) -> usize {
    let mut old: *mut __locale_struct = uselocale_foreign(locale);
    let mut result: usize = wcsftime_21(to, size, format, time);
    uselocale_foreign(old);
    return result;
}
pub unsafe fn wctrans_23(mut name: *const libc::c_char) -> *const i32 {
    if (libc::strcmp(name, (c"tolower".as_ptr().cast_mut()).cast_const())) == (0) {
        return 1 as *const i32;
    }
    return (if (libc::strcmp(name, (c"toupper".as_ptr().cast_mut()).cast_const())) == (0) {
        2_i64
    } else {
        0_i64
    }) as *const i32;
}
pub unsafe fn wctrans_l_24(
    mut name: *const libc::c_char,
    mut locale: *mut __locale_struct,
) -> *const i32 {
    return wctrans_23(name);
}
pub unsafe fn towctrans_l_25(
    mut c: u32,
    mut mapping: *const i32,
    mut locale: *mut __locale_struct,
) -> u32 {
    'switch: {
        match { mapping as i64 } {
            __v if __v == 1_i64 => {
                return towlower_l_foreign(c, locale);
            }
            __v if __v == 2_i64 => {
                return towupper_l_foreign(c, locale);
            }
            _ => {
                return c;
            }
        }
    };
    0_u32
}
pub unsafe fn visit_26(
    mut node: *const ::libc::c_void,
    mut which: u32,
    mut closure: *mut ::libc::c_void,
) {
    if ((which) == ((1_i32) as u32)) || ((which) == ((3_i32) as u32)) {
        (*(closure as *mut i32)) += *(*(node as *const *mut i32));
    }
}
pub unsafe fn cmp_27(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return (*(a as *const i32)) - (*(b as *const i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: f64 = 0.5_f64;
    let mut b: f32 = 0.25_f32;
    let mut c: f64 = 2_f64;
    let mut d: f64 = 9_f64;
    libc::printf(
        (c"%g %g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((0_f64).sin()) as f64) + (((a).cos()) * (0_f64)),
        ((b).sqrt()) as f64,
        ((c).powf(3_f64)) as f64,
        ((d).sqrt()) as f64,
    );
    libc::printf(
        (c"%g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((-3_i32 as f64).abs()) as f64,
        fadd_foreign(1.5_f64, 2_f64) as f64,
        (libc::strtod(
            (c"2.5".as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
        )) as f64,
    );
    libc::printf(
        (c"%.4f %.4f %.4f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        j0l_foreign(1_f64) as f64,
        gammal_foreign(5_f64) as f64,
        roundevenl_foreign(2.5_f64) as f64,
    );
    let mut sign: i32 = 0_i32;
    libc::printf(
        (c"%.4f %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        lgammal_r_foreign(-0.5_f64, &mut sign as *mut i32) as f64,
        sign,
        finitel_foreign(1_f64),
    );
    libc::printf(
        (c"%g %g %g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (1_f64) + (2_f64),
        (3_f64) * (4_f64),
        (1_f64) / (4_f64),
        (16_f64).sqrt(),
        (2_f64).mul_add(3_f64, 4_f64),
    );
    let mut z: ::libcc2rs::Complex<f64> = libcc2rs::c_clog10(
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(100_f64),
    );
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (z).re,
        (z).im,
    );
    let mut w: ::libcc2rs::Complex<f32> = libcc2rs::c_csqrtf(
        <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(-4_i32 as f32),
    );
    libc::printf(
        (c"%g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((w).re) as f64,
        ((w).im) as f64,
    );
    let mut pointer: Option<unsafe fn(f64) -> f64> =
        Some(fabsl_pointer_28 as unsafe fn(f64) -> f64);
    libc::printf(
        (c"%g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (pointer).unwrap()(-7_i32 as f64) as f64,
        ((pointer) == (Some(fabsl_pointer_28 as unsafe fn(f64) -> f64))) as i32,
    );
    let mut end: *mut i32 = std::ptr::null_mut();
    let mut loc: *mut __locale_struct = newlocale_foreign(
        ((((((((((((1) << (0)) | ((1) << (1))) | ((1) << (2))) | ((1) << (3)))
            | ((1) << (4)))
            | ((1) << (5)))
            | ((1) << (7)))
            | ((1) << (8)))
            | ((1) << (9)))
            | ((1) << (10)))
            | ((1) << (11)))
            | ((1) << (12)),
        (c"C".as_ptr().cast_mut()).cast_const(),
        std::ptr::null_mut(),
    );
    libc::printf(
        (c"%ld %lu %g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        wcstol_l_17(
            ([49 as i32, 50 as i32, 120 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
            &mut end as *mut *mut i32,
            10,
            loc,
        ),
        wcstoul_l_18(
            ([102 as i32, 102 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            16,
            loc,
        ),
        wcstod_l_19(
            ([49 as i32, 46 as i32, 53 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
            std::ptr::null_mut(),
            loc,
        ),
        ((*end) == (120 as i32)) as i32,
    );
    libc::printf(
        (c"%jd %ju %lld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_api::wcstol(
            ([45 as i32, 53 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            10,
        ),
        libcc2rs::c_api::wcstoul(
            ([53 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            10,
        ),
        libcc2rs::c_api::wcstol(
            ([55 as i32, 55 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            10,
        ),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*wcschrnul_16(
            ([97 as i32, 98 as i32, 99 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
            122 as i32,
        )) == (0)) as i32,
        ((*wcschrnul_16(
            ([97 as i32, 98 as i32, 99 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const(),
            98 as i32,
        )) == (98 as i32)) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (({
            let _mapping: *const i32 =
                wctrans_l_24((c"toupper".as_ptr().cast_mut()).cast_const(), loc);
            let _locale: *mut __locale_struct = loc;
            towctrans_l_25((97 as i32) as u32, _mapping, _locale)
        }) == ((65 as i32) as u32)) as i32,
    );
    let mut tm: ::libc::tm = std::mem::zeroed();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*strptime_l_4(
            (c"2024-03-05".as_ptr().cast_mut()).cast_const(),
            (c"%Y-%m-%d".as_ptr().cast_mut()).cast_const(),
            &mut tm as *mut ::libc::tm,
            loc,
        )) as i32)
            == (0)) as i32,
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        tm.tm_year,
        tm.tm_mon,
        tm.tm_mday,
    );
    let mut text: [i32; 20] = [0_i32; 20];
    libc::printf(
        (c"%zu %ls\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        wcsftime_l_22(
            text.as_mut_ptr(),
            20_usize,
            ([37 as i32, 89 as i32, 0 as i32].as_ptr().cast_mut()).cast_const(),
            (&raw mut tm as *mut ::libc::tm).cast_const(),
            loc,
        ),
        text.as_mut_ptr(),
    );
    freelocale_foreign(loc);
    let mut q: imaxdiv_t = __cpp2rust_imaxdiv_0(-17_i32 as i64, 5_i64);
    libc::printf(
        (c"%jd %jd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        q.quot,
        q.rem,
    );
    let mut dec: i32 = 0_i32;
    let mut neg: i32 = 0_i32;
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        qecvt_foreign(3.25_f64, 4, &mut dec as *mut i32, &mut neg as *mut i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dec,
        neg,
    );
    let mut buf: [libc::c_char; 40] = [0 as libc::c_char; 40];
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        qgcvt_foreign(2.5_f64, 5, buf.as_mut_ptr()),
    );
    let mut m: *mut libc::c_char = memalign_foreign(64_usize, 100_usize) as *mut libc::c_char;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((m as usize).wrapping_rem(64_usize)) as i32,
        ((malloc_usable_size_foreign(m as *mut ::libc::c_void)) >= (100_usize)) as i32,
    );
    (*m.offset((99) as isize)) = 1 as libc::c_char;
    c_free(m as *mut ::libc::c_void);
    m = valloc_foreign(10_usize) as *mut libc::c_char;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((m as usize).wrapping_rem(4096_usize)) as i32,
    );
    c_free(m as *mut ::libc::c_void);
    m = pvalloc_foreign(10_usize) as *mut libc::c_char;
    (*m.offset((4095) as isize)) = 2 as libc::c_char;
    c_free(m as *mut ::libc::c_void);
    let mut address: ::libc::in_addr =
        inet_makeaddr_foreign(127 as ::libc::in_addr_t, 258 as ::libc::in_addr_t);
    libc::printf(
        (c"%s %x %x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        inet_ntoa_foreign(address),
        inet_lnaof_foreign(address),
        inet_netof_foreign(address),
    );
    address = inet_makeaddr_foreign(12625921 as ::libc::in_addr_t, 7 as ::libc::in_addr_t);
    libc::printf(
        (c"%s %x %x\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        inet_ntoa_foreign(address),
        inet_lnaof_foreign(address),
        inet_netof_foreign(address),
    );
    let mut host: hostent = <hostent>::default();
    let mut hp: *mut hostent = std::ptr::null_mut();
    let mut error: i32 = 0_i32;
    let mut space: [libc::c_char; 2048] = [0 as libc::c_char; 2048];
    let mut r: i32 = {
        let ___buf: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        gethostbyname_r_foreign(
            (c"localhost".as_ptr().cast_mut()).cast_const(),
            &mut host as *mut hostent,
            ___buf,
            ___buflen,
            &mut hp as *mut *mut hostent,
            &mut error as *mut i32,
        )
    };
    libc::printf(
        (c"%d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        r,
        (*hp).h_name,
        (((*hp).h_addrtype) == (libc::AF_INET)) as i32,
    );
    hp = gethostbyname2_foreign(
        (c"127.0.0.1".as_ptr().cast_mut()).cast_const(),
        libc::AF_INET,
    );
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*hp).h_name,
        (*(*(*hp).h_addr_list.offset((0) as isize)).offset((0) as isize)) as i32,
    );
    let mut home: ::libc::in_addr = {
        let mut __record: ::libc::in_addr = std::mem::zeroed();
        __record.s_addr =
            (u32::to_be((2130706433 as ::libc::in_addr_t) as u32)) as ::libc::in_addr_t;
        __record
    };
    hp = {
        let ___addr: *const ::libc::c_void =
            (&mut home as *mut ::libc::in_addr) as *const ::libc::c_void;
        let ___len: u32 = ::std::mem::size_of::<::libc::in_addr>() as u32;
        gethostbyaddr_foreign(___addr, ___len, libc::AF_INET)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((!(hp).is_null()) && (((*hp).h_length) == (4))) as i32,
    );
    let mut serv: servent = <servent>::default();
    let mut sp: *mut servent = std::ptr::null_mut();
    r = {
        let ___buf: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        getservbyname_r_foreign(
            (c"http".as_ptr().cast_mut()).cast_const(),
            (c"tcp".as_ptr().cast_mut()).cast_const(),
            &mut serv as *mut servent,
            ___buf,
            ___buflen,
            &mut sp as *mut *mut servent,
        )
    };
    if !(sp).is_null() {
        libc::printf(
            (c"%d %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            r,
            (*sp).s_name,
            (u16::from_be((*sp).s_port as u16)) as i32,
        );
    } else {
        libc::printf((c"no services\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    r = {
        let ___buf: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        getservbyname_r_foreign(
            (c"no-such".as_ptr().cast_mut()).cast_const(),
            (c"tcp".as_ptr().cast_mut()).cast_const(),
            &mut serv as *mut servent,
            ___buf,
            ___buflen,
            &mut sp as *mut *mut servent,
        )
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sp).is_null()) as i32,
    );
    let mut proto: protoent = <protoent>::default();
    let mut pp: *mut protoent = std::ptr::null_mut();
    r = {
        let ___buf: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        getprotobynumber_r_foreign(
            6,
            &mut proto as *mut protoent,
            ___buf,
            ___buflen,
            &mut pp as *mut *mut protoent,
        )
    };
    if !(pp).is_null() {
        libc::printf(
            (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            r,
            (*pp).p_name,
        );
    } else {
        libc::printf((c"no protocols\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    setprotoent_foreign(0);
    let mut n: i32 = 0;
    'loop_: while !({
        pp = getprotoent_foreign();
        pp
    })
    .is_null()
    {
        n.prefix_inc();
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    endprotoent_foreign();
    let mut rp: *mut rpcent = getrpcbynumber_foreign(100000);
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if !(rp).is_null() {
            (*rp).r_name
        } else {
            c"none".as_ptr().cast_mut()
        },
    );
    let mut np: *mut netent = getnetbyname_foreign((c"loopback".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if !(np).is_null() {
            (*np).n_name
        } else {
            c"none".as_ptr().cast_mut()
        },
    );
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    libc::fputs(
        (c"# no\nalice:x:1:2:A:/home/a:/bin/sh\nbad\nbob:x:3:4::/:/bin/false\n"
            .as_ptr()
            .cast_mut())
        .cast_const(),
        f,
    );
    libc::rewind(f);
    let mut pw: *mut ::libc::passwd = fgetpwent_foreign(f);
    libc::printf(
        (c"%s %d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*pw).pw_name,
        (*pw).pw_uid,
        (*pw).pw_dir,
    );
    let mut user: ::libc::passwd = std::mem::zeroed();
    r = {
        let ___buffer: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        fgetpwent_r_foreign(
            f,
            &mut user as *mut ::libc::passwd,
            ___buffer,
            ___buflen,
            &mut pw as *mut *mut ::libc::passwd,
        )
    };
    libc::printf(
        (c"%d %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        r,
        (*pw).pw_name,
        user.pw_shell,
    );
    r = {
        let ___buffer: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        fgetpwent_r_foreign(
            f,
            &mut user as *mut ::libc::passwd,
            ___buffer,
            ___buflen,
            &mut pw as *mut *mut ::libc::passwd,
        )
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((r) == (libc::ENOENT)) as i32,
        ((pw).is_null()) as i32,
    );
    libc::fclose(f);
    f = libc::tmpfile();
    let mut members: [*mut libc::c_char; 3] = [
        c"x".as_ptr().cast_mut(),
        c"y".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    let mut g: ::libc::group = {
        let mut __record: ::libc::group = std::mem::zeroed();
        __record.gr_name = c"wheel".as_ptr().cast_mut();
        __record.gr_passwd = c"*".as_ptr().cast_mut();
        __record.gr_gid = 10_u32;
        __record.gr_mem = members.as_mut_ptr();
        __record
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        putgrent_foreign((&raw mut g as *mut ::libc::group).cast_const(), f),
    );
    libc::rewind(f);
    libc::fgets(buf.as_mut_ptr(), 40, f);
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        buf.as_mut_ptr(),
    );
    libc::rewind(f);
    let mut gp: *mut ::libc::group = fgetgrent_foreign(f);
    libc::printf(
        (c"%s %d %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*gp).gr_name,
        (*gp).gr_gid,
        *(*gp).gr_mem.offset((0) as isize),
        *(*gp).gr_mem.offset((1) as isize),
    );
    libc::fclose(f);
    setpwent_foreign();
    r = {
        let ___buffer: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        getpwent_r_foreign(
            &mut user as *mut ::libc::passwd,
            ___buffer,
            ___buflen,
            &mut pw as *mut *mut ::libc::passwd,
        )
    };
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        r,
        user.pw_name,
    );
    endpwent_foreign();
    let mut group: ::libc::group = std::mem::zeroed();
    setgrent_foreign();
    r = {
        let ___buffer: *mut libc::c_char = space.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 2048]>();
        getgrent_r_foreign(
            &mut group as *mut ::libc::group,
            ___buffer,
            ___buflen,
            &mut gp as *mut *mut ::libc::group,
        )
    };
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        r,
        group.gr_name,
    );
    endgrent_foreign();
    let mut table: hsearch_data = hsearch_data {
        table: std::ptr::null_mut(),
        size: 0_u32,
        filled: 0_u32,
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        hcreate_r_1(5_usize, &mut table as *mut hsearch_data),
    );
    let mut keys: [[libc::c_char; 4]; 9] = [[0 as libc::c_char; 4]; 9];
    let mut item: libcc2rs::Entry = libcc2rs::Entry {
        key: std::ptr::null_mut(),
        data: std::ptr::null_mut(),
    };
    let mut found: *mut libcc2rs::Entry = std::ptr::null_mut();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (8) {
            'for_body: {
                libc::sprintf(
                    (keys.as_mut_ptr().offset((i) as isize) as *mut libc::c_char)
                        as *mut libc::c_char,
                    (c"k%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    i,
                );
                item.key = keys.as_mut_ptr().offset((i) as isize) as *mut libc::c_char;
                item.data = (keys.as_mut_ptr().offset((i) as isize) as *mut [libc::c_char; 4])
                    as *mut ::libc::c_void;
                let mut ok: i32 = hsearch_r_3(
                    item,
                    1_u32,
                    &mut found as *mut *mut libcc2rs::Entry,
                    &mut table as *mut hsearch_data,
                );
                libc::printf(
                    (c"%d%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ok,
                    if ok != 0 {
                        c" ".as_ptr().cast_mut()
                    } else {
                        if (*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOMEM) {
                            c" full ".as_ptr().cast_mut()
                        } else {
                            c"?".as_ptr().cast_mut()
                        }
                    },
                );
            }
            i.prefix_inc();
        }
    }
    item.key = c"k3".as_ptr().cast_mut();
    libc::printf(
        (c"\n%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        hsearch_r_3(
            item,
            0_u32,
            &mut found as *mut *mut libcc2rs::Entry,
            &mut table as *mut hsearch_data,
        ),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*((*found).data as *mut [libc::c_char; 4])).as_mut_ptr(),
    );
    item.key = c"no".as_ptr().cast_mut();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        hsearch_r_3(
            item,
            0_u32,
            &mut found as *mut *mut libcc2rs::Entry,
            &mut table as *mut hsearch_data,
        ),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESRCH)) as i32,
    );
    hdestroy_r_2(&mut table as *mut hsearch_data);
    let mut root: *mut ::libc::c_void = 0 as *mut ::libc::c_void;
    let mut values: [i32; 4] = [5, 1, 9, 3];
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                libcc2rs::tsearch(
                    (values.as_mut_ptr().offset((i) as isize) as *mut i32) as *const ::libc::c_void,
                    &mut root as *mut *mut ::libc::c_void,
                    std::mem::transmute::<
                        Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
                        Option<
                            unsafe extern "C" fn(
                                *const ::libc::c_void,
                                *const ::libc::c_void,
                            ) -> i32,
                        >,
                    >(Some(
                        cmp_27 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
                    )),
                );
            }
            i.prefix_inc();
        }
    }
    libcc2rs::twalk_r(
        (root).cast_const(),
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, u32, *mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, u32, *mut ::libc::c_void)>,
        >(Some(
            visit_26 as unsafe fn(*const ::libc::c_void, u32, *mut ::libc::c_void),
        )),
        (&mut sum as *mut i32) as *mut ::libc::c_void,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sum,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((ulimit_6(1_i32, Box::new([]))) > (0_i64)) as i32,
        ((ulimit_6(99, Box::new([]))) == (-1_i32 as i64)) as i32,
    );
    0
}
pub unsafe fn fabsl_pointer_28(mut arg0: f64) -> f64 {
    return (arg0).abs();
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(getrlimit_foreign = getrlimit(a0: u32 , a1: *mut rlimit , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setrlimit_foreign = setrlimit(a0: u32 , a1: *const rlimit , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(towlower_l_foreign = towlower_l(a0: u32 , a1: *mut __locale_struct , ) -> u32 );
::libcc2rs::foreign_function_unsafe!(towupper_l_foreign = towupper_l(a0: u32 , a1: *mut __locale_struct , ) -> u32 );
::libcc2rs::foreign_function_unsafe!(fadd_foreign = fadd(a0: f64 , a1: f64 , ) -> f32 );
::libcc2rs::foreign_function_unsafe!(j0l_foreign = j0(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(gammal_foreign = gamma(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(roundevenl_foreign = roundeven(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(lgammal_r_foreign = lgamma_r(a0: f64 , a1: *mut i32 , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(finitel_foreign = finite(a0: f64 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
::libcc2rs::foreign_function_unsafe!(qecvt_foreign = ecvt(a0: f64 , a1: i32 , a2: *mut i32 , a3: *mut i32 , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(qgcvt_foreign = gcvt(a0: f64 , a1: i32 , a2: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(memalign_foreign = memalign(a0: usize , a1: usize , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(malloc_usable_size_foreign = malloc_usable_size(a0: *mut ::libc::c_void , ) -> usize );
::libcc2rs::foreign_function_unsafe!(valloc_foreign = valloc(a0: usize , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(pvalloc_foreign = pvalloc(a0: usize , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(inet_makeaddr_foreign = inet_makeaddr(a0: ::libc::in_addr_t , a1: ::libc::in_addr_t , ) -> ::libc::in_addr );
::libcc2rs::foreign_function_unsafe!(inet_ntoa_foreign = inet_ntoa(a0: ::libc::in_addr , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(inet_lnaof_foreign = inet_lnaof(a0: ::libc::in_addr , ) -> ::libc::in_addr_t );
::libcc2rs::foreign_function_unsafe!(inet_netof_foreign = inet_netof(a0: ::libc::in_addr , ) -> ::libc::in_addr_t );
::libcc2rs::foreign_function_unsafe!(gethostbyname_r_foreign = gethostbyname_r(a0: *const libc::c_char , a1: *mut hostent , a2: *mut libc::c_char , a3: usize , a4: *mut *mut hostent , a5: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(gethostbyname2_foreign = gethostbyname2(a0: *const libc::c_char , a1: i32 , ) -> *mut hostent );
::libcc2rs::foreign_function_unsafe!(gethostbyaddr_foreign = gethostbyaddr(a0: *const ::libc::c_void , a1: u32 , a2: i32 , ) -> *mut hostent );
::libcc2rs::foreign_function_unsafe!(getservbyname_r_foreign = getservbyname_r(a0: *const libc::c_char , a1: *const libc::c_char , a2: *mut servent , a3: *mut libc::c_char , a4: usize , a5: *mut *mut servent , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getprotobynumber_r_foreign = getprotobynumber_r(a0: i32 , a1: *mut protoent , a2: *mut libc::c_char , a3: usize , a4: *mut *mut protoent , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setprotoent_foreign = setprotoent(a0: i32 , ) -> ());
::libcc2rs::foreign_function_unsafe!(getprotoent_foreign = getprotoent() -> *mut protoent );
::libcc2rs::foreign_function_unsafe!(endprotoent_foreign = endprotoent() -> ());
::libcc2rs::foreign_function_unsafe!(getrpcbynumber_foreign = getrpcbynumber(a0: i32 , ) -> *mut rpcent );
::libcc2rs::foreign_function_unsafe!(getnetbyname_foreign = getnetbyname(a0: *const libc::c_char , ) -> *mut netent );
::libcc2rs::foreign_function_unsafe!(fgetpwent_foreign = fgetpwent(a0: *mut ::libc::FILE , ) -> *mut ::libc::passwd );
::libcc2rs::foreign_function_unsafe!(fgetpwent_r_foreign = fgetpwent_r(a0: *mut ::libc::FILE , a1: *mut ::libc::passwd , a2: *mut libc::c_char , a3: usize , a4: *mut *mut ::libc::passwd , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(putgrent_foreign = putgrent(a0: *const ::libc::group , a1: *mut ::libc::FILE , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(fgetgrent_foreign = fgetgrent(a0: *mut ::libc::FILE , ) -> *mut ::libc::group );
::libcc2rs::foreign_function_unsafe!(setpwent_foreign = setpwent() -> ());
::libcc2rs::foreign_function_unsafe!(getpwent_r_foreign = getpwent_r(a0: *mut ::libc::passwd , a1: *mut libc::c_char , a2: usize , a3: *mut *mut ::libc::passwd , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(endpwent_foreign = endpwent() -> ());
::libcc2rs::foreign_function_unsafe!(setgrent_foreign = setgrent() -> ());
::libcc2rs::foreign_function_unsafe!(getgrent_r_foreign = getgrent_r(a0: *mut ::libc::group , a1: *mut libc::c_char , a2: usize , a3: *mut *mut ::libc::group , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(endgrent_foreign = endgrent() -> ());
pub unsafe fn __cpp2rust_init_globals() {}
