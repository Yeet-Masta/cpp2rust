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
pub struct lconv {
    pub decimal_point: *mut libc::c_char,
    pub thousands_sep: *mut libc::c_char,
    pub grouping: *mut libc::c_char,
    pub int_curr_symbol: *mut libc::c_char,
    pub currency_symbol: *mut libc::c_char,
    pub mon_decimal_point: *mut libc::c_char,
    pub mon_thousands_sep: *mut libc::c_char,
    pub mon_grouping: *mut libc::c_char,
    pub positive_sign: *mut libc::c_char,
    pub negative_sign: *mut libc::c_char,
    pub int_frac_digits: libc::c_char,
    pub frac_digits: libc::c_char,
    pub p_cs_precedes: libc::c_char,
    pub p_sep_by_space: libc::c_char,
    pub n_cs_precedes: libc::c_char,
    pub n_sep_by_space: libc::c_char,
    pub p_sign_posn: libc::c_char,
    pub n_sign_posn: libc::c_char,
    pub int_p_cs_precedes: libc::c_char,
    pub int_p_sep_by_space: libc::c_char,
    pub int_n_cs_precedes: libc::c_char,
    pub int_n_sep_by_space: libc::c_char,
    pub int_p_sign_posn: libc::c_char,
    pub int_n_sign_posn: libc::c_char,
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
pub unsafe fn localeconv_0() -> *mut lconv {
    let mut strings: [*mut *mut libc::c_char; 10] = [
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).decimal_point
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).thousands_sep
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).grouping
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_curr_symbol
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).currency_symbol
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).mon_decimal_point
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).mon_thousands_sep
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).mon_grouping
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).positive_sign
            as *mut *mut libc::c_char,
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).negative_sign
            as *mut *mut libc::c_char,
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (10) {
            'for_body: {
                (*strings[(i) as usize]) = libcc2rs::c_locale_string_unsafe(i);
            }
            i.prefix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_frac_digits =
        libcc2rs::c_locale_number(0);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).frac_digits =
        libcc2rs::c_locale_number(1);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).p_cs_precedes =
        libcc2rs::c_locale_number(2);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).p_sep_by_space =
        libcc2rs::c_locale_number(3);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).n_cs_precedes =
        libcc2rs::c_locale_number(4);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).n_sep_by_space =
        libcc2rs::c_locale_number(5);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).p_sign_posn =
        libcc2rs::c_locale_number(6);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).n_sign_posn =
        libcc2rs::c_locale_number(7);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_p_cs_precedes =
        libcc2rs::c_locale_number(8);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_p_sep_by_space =
        libcc2rs::c_locale_number(9);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_n_cs_precedes =
        libcc2rs::c_locale_number(10);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_n_sep_by_space =
        libcc2rs::c_locale_number(11);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_p_sign_posn =
        libcc2rs::c_locale_number(12);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)).int_n_sign_posn =
        libcc2rs::c_locale_number(13);
    return &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_1)) as *mut lconv;
}
static mut result_1: std::cell::LazyCell<lconv> =
    std::cell::LazyCell::new(|| unsafe { <lconv>::default() });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct if_nameindex {
    pub if_index: u32,
    pub if_name: *mut libc::c_char,
}
pub unsafe fn if_nameindex_2() -> *mut if_nameindex {
    let mut count: i32 = 0;
    'loop_: while (libcc2rs::interface_at(count)) != (0_u32) {
        count.prefix_inc();
    }
    let mut names: *mut if_nameindex = (c_calloc(
        ((count) + (1)) as usize,
        ::std::mem::size_of::<if_nameindex>(),
    )) as *mut if_nameindex;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (count) {
            'for_body: {
                let mut name: [libc::c_char; 16] = [0 as libc::c_char; 16];
                (*names.offset((i) as isize)).if_index = libcc2rs::interface_at(i);
                if_indextoname_foreign((*names.offset((i) as isize)).if_index, name.as_mut_ptr());
                (*names.offset((i) as isize)).if_name = c_strdup((name.as_mut_ptr()).cast_const());
            }
            i.prefix_inc();
        }
    }
    return names;
}
pub unsafe fn if_freenameindex_3(mut names: *mut if_nameindex) {
    {
        let mut name: *mut if_nameindex = names;
        'loop_: while !((*name).if_name).is_null() {
            'for_body: {
                c_free((*name).if_name as *mut ::libc::c_void);
            }
            name.prefix_inc();
        }
    }
    c_free(names as *mut ::libc::c_void);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct wordexp_t {
    pub we_wordc: usize,
    pub we_wordv: *mut *mut libc::c_char,
    pub we_offs: usize,
}
pub unsafe fn wordfree_4(mut result: *mut wordexp_t) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (!((*result).we_wordv).is_null()) && ((i) < ((*result).we_wordc)) {
            'for_body: {
                c_free(
                    (*(*result)
                        .we_wordv
                        .offset((((*result).we_offs).wrapping_add(i)) as isize))
                        as *mut ::libc::c_void,
                );
            }
            i.prefix_inc();
        }
    }
    c_free((*result).we_wordv as *mut ::libc::c_void);
    (*result).we_wordv = std::ptr::null_mut();
    (*result).we_wordc = 0_usize;
}
pub unsafe fn wordexp_5(
    mut words: *const libc::c_char,
    mut result: *mut wordexp_t,
    mut flags: i32,
) -> i32 {
    if ((flags) & (8_i32)) != 0 {
        wordfree_4(result);
    }
    if !(((flags) & (2_i32)) != 0) {
        (*result).we_wordc = 0_usize;
        (*result).we_wordv = std::ptr::null_mut();
    }
    if !(((flags) & (1_i32)) != 0) {
        (*result).we_offs = 0_usize;
    }
    let mut status: i32 = libcc2rs::c_wordexp_unsafe(words, flags);
    if (status) != (0) {
        return status;
    }
    let mut word: *const libc::c_char = libcc2rs::c_next_word_unsafe();
    let mut used: usize = ((*result).we_offs).wrapping_add((*result).we_wordc);
    if !(!((*result).we_wordv).is_null()) {
        (*result).we_wordv = (c_calloc(
            (used).wrapping_add(1_usize),
            ::std::mem::size_of::<*mut libc::c_char>(),
        )) as *mut *mut libc::c_char;
    }
    'loop_: while !(word).is_null() {
        (*result).we_wordv = (c_realloc(
            (*result).we_wordv as *mut ::libc::c_void,
            (((used).wrapping_add(2_usize)) as u64)
                .wrapping_mul(::std::mem::size_of::<*mut libc::c_char>() as u64)
                as usize,
        )) as *mut *mut libc::c_char;
        (*(*result).we_wordv.offset((used.postfix_inc()) as isize)) = c_strdup(word);
        (*(*result).we_wordv.offset((used) as isize)) = std::ptr::null_mut();
        (*result).we_wordc.prefix_inc();
        word = libcc2rs::c_next_word_unsafe();
    }
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::setlocale(6, (c"C".as_ptr().cast_mut()).cast_const()),
    );
    let mut conv: *mut lconv = localeconv_0();
    libc::printf(
        (c"[%s] [%s] [%s] %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*conv).decimal_point,
        (*conv).thousands_sep,
        (*conv).currency_symbol,
        (((*conv).frac_digits as i32) == (127)) as i32,
    );
    let mut c: *mut __locale_struct = newlocale_foreign(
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
        0 as *mut __locale_struct,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!((c).is_null())) as i32,
    );
    let mut end: *mut libc::c_char = std::ptr::null_mut();
    libc::printf(
        (c"%g %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        strtod_l_foreign(
            (c"2.5x".as_ptr().cast_mut()).cast_const(),
            &mut end as *mut *mut libc::c_char,
            c,
        ),
        end,
    );
    libc::printf(
        (c"%ld %lu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        strtol_l_foreign(
            (c"-42".as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            10,
            c,
        ),
        strtoul_l_foreign(
            (c"ff".as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            16,
            c,
        ),
    );
    let mut t: ::libc::time_t = 86400 as ::libc::time_t;
    let mut tm: ::libc::tm = std::mem::zeroed();
    libc::gmtime_r(
        (&raw mut t as *mut ::libc::time_t).cast_const(),
        &mut tm as *mut ::libc::tm,
    );
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    {
        let ___s: *mut libc::c_char = text.as_mut_ptr();
        let ___maxsize: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
        strftime_l_foreign(
            ___s,
            ___maxsize,
            (c"%A %d %B %Y".as_ptr().cast_mut()).cast_const(),
            (&raw mut tm as *mut ::libc::tm).cast_const(),
            c,
        )
    };
    libc::puts((text.as_mut_ptr()).cast_const());
    let mut old: *mut __locale_struct = uselocale_foreign(c);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((old) == (-1_i64 as *mut __locale_struct)) as i32,
        ((uselocale_foreign(0 as *mut __locale_struct)) == (c)) as i32,
    );
    uselocale_foreign(old);
    let mut copy: *mut __locale_struct = duplocale_foreign(c);
    freelocale_foreign(c);
    freelocale_foreign(copy);
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_strfmon_unsafe(
            text.as_mut_ptr(),
            ::std::mem::size_of::<[libc::c_char; 64]>(),
            None,
            (c"%n".as_ptr().cast_mut()).cast_const(),
            &Box::<[VaArg]>::from([(1234.567_f64).into()]),
        ),
    );
    libc::puts((text.as_mut_ptr()).cast_const());
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_strfmon_unsafe(
            text.as_mut_ptr(),
            ::std::mem::size_of::<[libc::c_char; 64]>(),
            None,
            (c"[%8.2i]".as_ptr().cast_mut()).cast_const(),
            &Box::<[VaArg]>::from([(2.5_f64).into()]),
        ),
    );
    libc::puts((text.as_mut_ptr()).cast_const());
    libc::setenv(
        (c"NAME".as_ptr().cast_mut()).cast_const(),
        (c"two words".as_ptr().cast_mut()).cast_const(),
        1,
    );
    let mut words: wordexp_t = <wordexp_t>::default();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        wordexp_5(
            (c"one $NAME \'a b\' \"$NAME\"".as_ptr().cast_mut()).cast_const(),
            &mut words as *mut wordexp_t,
            0,
        ),
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (words.we_wordc) {
            'for_body: {
                libc::printf(
                    (c"<%s>".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    *words.we_wordv.offset((i) as isize),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
    wordfree_4(&mut words as *mut wordexp_t);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((wordexp_5(
            (c"a | b".as_ptr().cast_mut()).cast_const(),
            &mut words as *mut wordexp_t,
            0,
        )) == (2_i32)) as i32,
    );
    let mut list: *mut if_nameindex = if_nameindex_2();
    let mut loop_: i32 = 0;
    {
        let mut i: *mut if_nameindex = list;
        'loop_: while ((*i).if_index != 0) || (!((*i).if_name).is_null()) {
            'for_body: {
                loop_ |= !(libc::strcmp(
                    ((*i).if_name).cast_const(),
                    (c"lo".as_ptr().cast_mut()).cast_const(),
                ) != 0) as i32;
            }
            i.prefix_inc();
        }
    }
    if_freenameindex_3(list);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        loop_,
    );
    let mut name: [libc::c_char; 16] = [0 as libc::c_char; 16];
    libc::printf(
        (c"%s %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        if_indextoname_foreign(
            libc::if_nametoindex((c"lo".as_ptr().cast_mut()).cast_const()),
            name.as_mut_ptr(),
        ),
        libc::if_nametoindex((c"nosuch".as_ptr().cast_mut()).cast_const()),
    );
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
::libcc2rs::foreign_function_unsafe!(if_indextoname_foreign = if_indextoname(a0: u32 , a1: *mut libc::c_char , ) -> *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(strtod_l_foreign = strtod_l(a0: *const libc::c_char , a1: *mut *mut libc::c_char , a2: *mut __locale_struct , ) -> f64 );
::libcc2rs::foreign_function_unsafe!(strtol_l_foreign = strtol_l(a0: *const libc::c_char , a1: *mut *mut libc::c_char , a2: i32 , a3: *mut __locale_struct , ) -> i64 );
::libcc2rs::foreign_function_unsafe!(strtoul_l_foreign = strtoul_l(a0: *const libc::c_char , a1: *mut *mut libc::c_char , a2: i32 , a3: *mut __locale_struct , ) -> u64 );
::libcc2rs::foreign_function_unsafe!(strftime_l_foreign = strftime_l(a0: *mut libc::c_char , a1: usize , a2: *const libc::c_char , a3: *const ::libc::tm , a4: *mut __locale_struct , ) -> usize );
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {}
