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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_time_fields {
    pub has_half: bool,
    pub is_afternoon: bool,
    pub has_century: bool,
    pub has_short_year: bool,
    pub has_month: bool,
    pub has_day: bool,
    pub has_weekday: bool,
    pub has_yearday: bool,
    pub completes: bool,
    pub week_kind: libc::c_char,
    pub week: i32,
    pub century: i32,
    pub short_year: i32,
}
impl std___cpp2rust_time_fields {
    pub unsafe fn __add(
        this: LvalueRef<Self>,
        mut kind: libc::c_char,
        time: LvalueRef<::libc::tm>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_time_fields;
        let time = time.as_ptr() as *mut ::libc::tm;
        'switch: {
            match { kind as i32 } {
                __v if __v == (('p' as libc::c_char) as i32)
                    || __v == (('r' as libc::c_char) as i32) =>
                {
                    (*this).has_half = true;
                    (*this).is_afternoon = ((*time).tm_hour) >= (12);
                    break 'switch;
                }
                __v if __v == (('I' as libc::c_char) as i32)
                    || __v == (('l' as libc::c_char) as i32) =>
                {
                    if ((*this).has_half) && ((*this).is_afternoon) {
                        (*time).tm_hour = (((*time).tm_hour) % (12)) + (12);
                    }
                    break 'switch;
                }
                __v if __v == (('C' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    (*this).has_century = true;
                    (*this).century = (((*time).tm_year) + (1900)) / (100);
                    if (*this).has_short_year {
                        (*time).tm_year += (*this).short_year;
                    }
                    break 'switch;
                }
                __v if __v == (('y' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    (*this).has_short_year = true;
                    (*this).short_year = (((*time).tm_year) + (1900)) % (100);
                    if (*this).has_century {
                        (*time).tm_year =
                            ((((*this).century) * (100)) + ((*this).short_year)) - (1900);
                    }
                    break 'switch;
                }
                __v if __v == (('Y' as libc::c_char) as i32) => {
                    (*this).completes = true;
                    break 'switch;
                }
                __v if __v == (('b' as libc::c_char) as i32)
                    || __v == (('B' as libc::c_char) as i32)
                    || __v == (('h' as libc::c_char) as i32)
                    || __v == (('m' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_month = true;
                        (*this).has_month
                    };
                    break 'switch;
                }
                __v if __v == (('d' as libc::c_char) as i32)
                    || __v == (('e' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_day = true;
                        (*this).has_day
                    };
                    break 'switch;
                }
                __v if __v == (('a' as libc::c_char) as i32)
                    || __v == (('A' as libc::c_char) as i32)
                    || __v == (('u' as libc::c_char) as i32)
                    || __v == (('w' as libc::c_char) as i32) =>
                {
                    (*this).has_weekday = true;
                    break 'switch;
                }
                __v if __v == (('j' as libc::c_char) as i32) => {
                    (*this).has_yearday = true;
                    break 'switch;
                }
                __v if __v == (('U' as libc::c_char) as i32)
                    || __v == (('W' as libc::c_char) as i32) =>
                {
                    (*this).week_kind = kind;
                    break 'switch;
                }
                __v if __v == (('D' as libc::c_char) as i32)
                    || __v == (('F' as libc::c_char) as i32)
                    || __v == (('c' as libc::c_char) as i32)
                    || __v == (('x' as libc::c_char) as i32) =>
                {
                    (*this).completes = {
                        (*this).has_month = {
                            (*this).has_day = true;
                            (*this).has_day
                        };
                        (*this).has_month
                    };
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    pub unsafe fn __complete(this: LvalueRef<Self>, time: LvalueRef<::libc::tm>) {
        let this = this.as_ptr() as *mut std___cpp2rust_time_fields;
        let time = time.as_ptr() as *mut ::libc::tm;
        let mut year: i64 = ((*time).tm_year as i64) + (1900_i64);
        let mut is_leap: bool = (((year) % (4_i64)) == (0_i64))
            && ((((year) % (100_i64)) != (0_i64)) || (((year) % (400_i64)) == (0_i64)));
        let mut has_date: bool = ((*this).has_month) && ((*this).has_day);
        if (((*this).week_kind as i32) != (0)) && ((*this).has_weekday) && (!((*this).has_yearday))
        {
            let mut start: i32 = if ((*this).week_kind as i32) == (('U' as libc::c_char) as i32) {
                0
            } else {
                1
            };
            (*time).tm_yday =
                (((((7) + (start)) - (std___cpp2rust_time_fields::__weekday(year, 0))) % (7))
                    + ((((*this).week) - (1)) * (7)))
                    + (((((*time).tm_wday) - (start)) + (7)) % (7));
            (*this).has_yearday = true;
        } else if !((*this).completes) {
            return;
        }
        if (!(has_date)) && ((*this).has_yearday) {
            let mut month: i32 = 0;
            let mut days: i32 = (*time).tm_yday;
            'loop_: while ((month) < (11))
                && ((days) >= (std___cpp2rust_time_fields::__days_of(month, is_leap)))
            {
                days -= std___cpp2rust_time_fields::__days_of(month, is_leap);
                month.prefix_inc();
            }
            if !((*this).has_month) {
                (*time).tm_mon = month;
            }
            if !((*this).has_day) {
                (*time).tm_mday = (days) + (1);
            }
        }
        if (((*time).tm_mon) < (0)) || (((*time).tm_mon) > (11)) {
            return;
        }
        let mut days: i32 = ((*time).tm_mday) - (1);
        {
            let mut month: i32 = 0;
            'loop_: while (month) < ((*time).tm_mon) {
                'for_body: {
                    days += std___cpp2rust_time_fields::__days_of(month, is_leap);
                }
                month.prefix_inc();
            }
        }
        if !((*this).has_weekday) {
            (*time).tm_wday = std___cpp2rust_time_fields::__weekday(year, days);
        }
        if !((*this).has_yearday) {
            (*time).tm_yday = days;
        }
    }
    pub unsafe fn __weekday(mut year: i64, mut yearday: i32) -> i32 {
        let mut before: i64 = (year) + (399_i64);
        return (((((((before) + ((before) / (4_i64))) - ((before) / (100_i64)))
            + ((before) / (400_i64)))
            + (1_i64))
            + (yearday as i64))
            % (7_i64)) as i32;
    }
    pub unsafe fn __days_of(mut month: i32, mut is_leap: bool) -> i32 {
        return if (month) == (1) {
            if is_leap { 29 } else { 28 }
        } else {
            (31) - ((((month) == (3)) || ((month) == (5)) || ((month) == (8)) || ((month) == (10)))
                as i32)
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_time_fields {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_time_fields {
                has_half: false,
                is_afternoon: false,
                has_century: false,
                has_short_year: false,
                has_month: false,
                has_day: false,
                has_weekday: false,
                has_yearday: false,
                completes: false,
                week_kind: (0 as libc::c_char),
                week: 0,
                century: 0,
                short_year: 0,
            }
        }
    }
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_get_time {
    pub time: *mut ::libc::tm,
    pub format: *const libc::c_char,
}
pub unsafe fn get_time_1(
    mut time: *mut ::libc::tm,
    mut format: *const libc::c_char,
) -> std___cpp2rust_get_time {
    return std___cpp2rust_get_time {
        time: time,
        format: format,
    };
}
pub unsafe fn __cpp2rust_skip_spaces_2(stream: LvalueRef<Stream>) {
    let stream = stream.as_ptr() as *mut Stream;
    'loop_: while ((*stream).is_good()) && (libcc2rs::ctype::isspace((*stream).peek()) != 0) {
        (*stream).get();
    }
}
pub unsafe fn __cpp2rust_get_number_3(
    stream: LvalueRef<Stream>,
    mut digits: i32,
    mut min: i32,
    mut max: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut i32;
    let mut number: i32 = 0;
    let mut read: i32 = 0;
    'loop_: while ((read) < (digits))
        && ((*stream).is_good())
        && (libcc2rs::ctype::isdigit((*stream).peek()) != 0)
    {
        if (((10) * (number)) + (((*stream).peek()) - (('0' as libc::c_char) as i32))) > (max) {
            return false;
        }
        number = ((10) * (number)) + (((*stream).get()) - (('0' as libc::c_char) as i32));
        read.prefix_inc();
    }
    if ((read) == (0)) || ((number) < (min)) {
        return false;
    }
    (*value) = number;
    return true;
}
pub unsafe fn __cpp2rust_get_name_4(
    stream: LvalueRef<Stream>,
    mut names: *const *const libc::c_char,
    mut count: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *mut i32;
    let mut name: Vec<libc::c_char> = vec![0];
    let _dtor_name = DestroyGuard::new(&raw mut name);
    'loop_: while ((*stream).is_good()) && (libcc2rs::ctype::isalpha((*stream).peek()) != 0) {
        {
            let mut __tmp_0 = { (libcc2rs::ctype::tolower((*stream).get())) as libc::c_char };
            (name).pop();
            (name).push(__tmp_0);
            (name).push(0)
        };
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (count) {
            'for_body: {
                let mut candidate: Vec<libc::c_char> = {
                    let mut __tmp_1 = { *names.offset((i) as isize) };
                    std::slice::from_raw_parts(
                        __tmp_1,
                        (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                };
                let _dtor_candidate = DestroyGuard::new(&raw mut candidate);
                if {
                    temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ((&name) == (&candidate))
                        || (((count) != (2))
                            && ((&name)
                                == (&(*temporary!(
                                    __tmp_2 = {
                                        let __range = (0_usize)
                                            ..::std::cmp::min(
                                                (0_usize).saturating_add(3_usize),
                                                (candidate).len() - 1,
                                            );
                                        let mut __tmp1 = (candidate)[__range].to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }
                                )))))
                } {
                    (*value) = i;
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_time_reader {
    pub stream: *mut Stream,
    pub time: *mut ::libc::tm,
    pub afternoon: bool,
    pub half_day: bool,
    pub fields: std___cpp2rust_time_fields,
}
impl std___cpp2rust_time_reader {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        time: LvalueRef<::libc::tm>,
    ) {
        let stream = stream.as_ptr() as *mut Stream;
        let time = time.as_ptr() as *mut ::libc::tm;
        (&raw mut (*this).stream).write(stream);
        (&raw mut (*this).time).write(time);
        (&raw mut (*this).afternoon).write(false);
        (&raw mut (*this).half_day).write(false);
        (&raw mut (*this).fields).write(<std___cpp2rust_time_fields>::default());
    }
    pub unsafe fn read(this: LvalueRef<Self>, mut format: *const libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_time_reader;
        let mut value: i32 = 0;
        'loop_: while ((*format) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if libcc2rs::ctype::isspace(((*format) as u8) as i32) != 0 {
                    __cpp2rust_skip_spaces_2(LvalueRef::bind((*this).stream));
                    break 'for_body;
                }
                if ((*format) as i32) != (('%' as libc::c_char) as i32) {
                    if (libcc2rs::ctype::tolower((*(*this).stream).peek()))
                        != (libcc2rs::ctype::tolower(((*format) as u8) as i32))
                    {
                        return false;
                    }
                    (*(*this).stream).get();
                    break 'for_body;
                }
                format.prefix_inc();
                if (((*format) as i32) == (('E' as libc::c_char) as i32))
                    || (((*format) as i32) == (('O' as libc::c_char) as i32))
                {
                    format.prefix_inc();
                }
                let mut good: bool = true;
                switch!(match (*format) as i32 {
                    __v if __v == (('a' as libc::c_char) as i32)
                        || __v == (('A' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_wday;
                            __cpp2rust_get_name_4(
                                LvalueRef::bind(_stream),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut days_6)).as_ptr(),
                                7,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('b' as libc::c_char) as i32)
                        || __v == (('B' as libc::c_char) as i32)
                        || __v == (('h' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_mon;
                            __cpp2rust_get_name_4(
                                LvalueRef::bind(_stream),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut months_5)).as_ptr(),
                                12,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('c' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%a %b %e %T %Y".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('C' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            2,
                            0,
                            99,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = ((value) * (100)) - (1900);
                        }
                        break;
                    }
                    __v if __v == (('d' as libc::c_char) as i32)
                        || __v == (('e' as libc::c_char) as i32) =>
                    {
                        __cpp2rust_skip_spaces_2(LvalueRef::bind((*this).stream));
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_mday;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                2,
                                1,
                                31,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('D' as libc::c_char) as i32)
                        || __v == (('x' as libc::c_char) as i32) =>
                    {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%m/%d/%y".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('F' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%Y-%m-%d".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('H' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_hour;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                23,
                                LvalueRef::bind(_value),
                            )
                        };
                        (*this).half_day = false;
                        break;
                    }
                    __v if __v == (('I' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            2,
                            1,
                            12,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_hour = (value) % (12);
                        }
                        (*this).half_day = true;
                        break;
                    }
                    __v if __v == (('j' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            3,
                            1,
                            366,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_yday = (value) - (1);
                        }
                        break;
                    }
                    __v if __v == (('m' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            2,
                            1,
                            12,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_mon = (value) - (1);
                        }
                        break;
                    }
                    __v if __v == (('M' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_min;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                59,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('n' as libc::c_char) as i32)
                        || __v == (('t' as libc::c_char) as i32) =>
                    {
                        __cpp2rust_skip_spaces_2(LvalueRef::bind((*this).stream));
                        break;
                    }
                    __v if __v == (('p' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_name_4(
                            LvalueRef::bind((*this).stream),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut halves_7)).as_ptr(),
                            2,
                            LvalueRef::bind(&mut value),
                        );
                        (*this).afternoon = (value) == (1);
                        break;
                    }
                    __v if __v == (('r' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%I:%M:%S %p".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('R' as libc::c_char) as i32) => {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%H:%M".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('S' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_sec;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                60,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('T' as libc::c_char) as i32)
                        || __v == (('X' as libc::c_char) as i32) =>
                    {
                        good = std___cpp2rust_time_reader::read(
                            LvalueRef::bind(this),
                            c"%H:%M:%S".as_ptr(),
                        );
                        break;
                    }
                    __v if __v == (('U' as libc::c_char) as i32)
                        || __v == (('W' as libc::c_char) as i32) =>
                    {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*this).fields.week;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                2,
                                0,
                                53,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('u' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            1,
                            1,
                            7,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_wday = (value) % (7);
                        }
                        break;
                    }
                    __v if __v == (('w' as libc::c_char) as i32) => {
                        good = {
                            let _stream: *mut Stream = (*this).stream;
                            let _value: *mut i32 = &mut (*(*this).time).tm_wday;
                            __cpp2rust_get_number_3(
                                LvalueRef::bind(_stream),
                                1,
                                0,
                                6,
                                LvalueRef::bind(_value),
                            )
                        };
                        break;
                    }
                    __v if __v == (('y' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            2,
                            0,
                            99,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = if (value) < (69) {
                                (value) + (100)
                            } else {
                                value
                            };
                        }
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i) < (2))
                                && (good)
                                && ((*(*this).stream).is_good())
                                && (libcc2rs::ctype::isdigit((*(*this).stream).peek()) != 0)
                            {
                                'for_body: {
                                    value = ((10) * (value))
                                        + (((*(*this).stream).get())
                                            - (('0' as libc::c_char) as i32));
                                    (*(*this).time).tm_year = (value) - (1900);
                                }
                                i.prefix_inc();
                            }
                        }
                        break;
                    }
                    __v if __v == (('Y' as libc::c_char) as i32) => {
                        good = __cpp2rust_get_number_3(
                            LvalueRef::bind((*this).stream),
                            4,
                            0,
                            9999,
                            LvalueRef::bind(&mut value),
                        );
                        if good {
                            (*(*this).time).tm_year = (value) - (1900);
                        }
                        break;
                    }
                    __v if __v == (('%' as libc::c_char) as i32) => {
                        good = ((*(*this).stream).peek()) == (('%' as libc::c_char) as i32);
                        (*(*this).stream).get();
                        break;
                    }
                    _ => {
                        good = false;
                    }
                });
                if !(good) {
                    return false;
                }
                if (((*format) as i32) != (('I' as libc::c_char) as i32))
                    && (((*format) as i32) != (('p' as libc::c_char) as i32))
                    && (((*format) as i32) != (('r' as libc::c_char) as i32))
                {
                    {
                        let _time: *mut ::libc::tm = (*this).time;
                        std___cpp2rust_time_fields::__add(
                            LvalueRef::bind(&raw mut (*this).fields),
                            *format,
                            LvalueRef::bind(_time),
                        )
                    };
                }
            }
            format.prefix_inc();
        }
        return true;
    }
}
pub unsafe fn operator_shr_8(
    stream: LvalueRef<Stream>,
    get: LvalueRef<Const<std___cpp2rust_get_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_ptr() as *mut Stream;
    let get = get.as_ptr() as *const std___cpp2rust_get_time;
    if (*stream).is_good() {
        __cpp2rust_skip_spaces_2(LvalueRef::bind(stream));
    }
    if !((*stream).is_good()) {
        (*stream).set_state(Stream::FAIL);
        return LvalueRef::bind(stream);
    }
    object!(
        reader,
        std___cpp2rust_time_reader::constructor_1(
            LvalueRef::bind(stream),
            LvalueRef::bind(&mut (*(*get).time))
        )
    );
    let mut good: bool =
        std___cpp2rust_time_reader::read(LvalueRef::bind(&raw mut reader), (*get).format);
    if (reader.half_day) && (reader.afternoon) {
        (*(*get).time).tm_hour += 12;
    }
    std___cpp2rust_time_fields::__complete(
        LvalueRef::bind(&raw mut reader.fields),
        LvalueRef::bind(&mut (*(*get).time)),
    );
    if (*stream).is_good() {
        (*stream).peek();
    }
    if !(good) {
        (*stream).set_state(Stream::FAIL);
    }
    return LvalueRef::bind(stream);
}
static mut months_5: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"january".as_ptr(),
            c"february".as_ptr(),
            c"march".as_ptr(),
            c"april".as_ptr(),
            c"may".as_ptr(),
            c"june".as_ptr(),
            c"july".as_ptr(),
            c"august".as_ptr(),
            c"september".as_ptr(),
            c"october".as_ptr(),
            c"november".as_ptr(),
            c"december".as_ptr(),
        ]
    });
static mut days_6: std::cell::LazyCell<[*const libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"sunday".as_ptr(),
            c"monday".as_ptr(),
            c"tuesday".as_ptr(),
            c"wednesday".as_ptr(),
            c"thursday".as_ptr(),
            c"friday".as_ptr(),
            c"saturday".as_ptr(),
        ]
    });
static mut halves_7: std::cell::LazyCell<[*const libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [c"am".as_ptr(), c"pm".as_ptr()] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_4: [ (*const libc::c_char, *const libc::c_char) ; 18] = ZeroInitialization::zero_init());
        temporary!(__tmp_3: CxxInitializerList<(*const libc::c_char, *const libc::c_char)> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<(*const libc::c_char, *const libc::c_char)> = temporary!(
            __tmp_3 = CxxInitializerList::new(
                temporary!(
                    __tmp_4 = [
                        (c"240131".as_ptr(), c"%y%m%d".as_ptr()),
                        (c"2024".as_ptr(), c"%y".as_ptr()),
                        (c"123".as_ptr(), c"%y".as_ptr()),
                        (c"1 2".as_ptr(), c"%d %m".as_ptr()),
                        (c"99".as_ptr(), c"%d".as_ptr()),
                        (c"31".as_ptr(), c"%d".as_ptr()),
                        (c"32".as_ptr(), c"%d".as_ptr()),
                        (c"60".as_ptr(), c"%H".as_ptr()),
                        (c"366".as_ptr(), c"%j".as_ptr()),
                        (c"367".as_ptr(), c"%j".as_ptr()),
                        (c"5x".as_ptr(), c"%d".as_ptr()),
                        (c"0".as_ptr(), c"%d".as_ptr()),
                        (c"00".as_ptr(), c"%d".as_ptr()),
                        (c"13".as_ptr(), c"%m".as_ptr()),
                        (c"012".as_ptr(), c"%d".as_ptr()),
                        (c"2024 54 1".as_ptr(), c"%Y %U %w".as_ptr()),
                        (c"24 05 3".as_ptr(), c"%y %U %w".as_ptr()),
                        (c"2024 05".as_ptr(), c"%Y %U".as_ptr()),
                    ]
                ) as *const (*const libc::c_char, *const libc::c_char),
                18
            )
        );
        let mut __begin1: *const (*const libc::c_char, *const libc::c_char) = (*__range1).begin();
        let mut __end1: *const (*const libc::c_char, *const libc::c_char) = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            object!(
                __decomp_9,
                (*const libc::c_char, *const libc::c_char),
                |__decomp_9| Constructor::construct(__decomp_9, ((__begin1).bind_lvalue_const(),))
            );
            let s: *mut *const libc::c_char = &mut *(__decomp_9).get_mut::<0>();
            let f: *mut *const libc::c_char = &mut *(__decomp_9).get_mut::<1>();
            let mut t: ::libc::tm = std::mem::zeroed();
            let mut i: Stream = {
                temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Stream::from_bytes(
                    string_bytes(
                        &(*temporary!(
                            __tmp_5 = std::slice::from_raw_parts(
                                *s,
                                (0..).take_while(|&i| *(*s).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        )),
                    ),
                    (Stream::IN) | Stream::IN,
                )
            };
            let _dtor_i = DestroyGuard::new(&raw mut i);
            {
                temporary!(__tmp_6: std___cpp2rust_get_time = ZeroInitialization::zero_init());
                {
                    let _stream: *mut Stream = &mut i;
                    temporary!(__tmp_6 = get_time_1(&mut t as *mut ::libc::tm, *f,));
                    operator_shr_8(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_6))
                }
            };
            let mut fa: bool = (i).is_failed();
            let mut e: bool = (i).is_eof();
            (i).clear(Stream::GOOD);
            {
                match ({
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            {
                                                {
                                                    {
                                                        {
                                                            {
                                                                {
                                                                    {
                                                                        {
                                                                            {
                                                                                {
                                                                                    {
                                                                                        {
                                                                                            ( *libcc2rs::cout_unsafe()  ).put_c_str((  * s   ) as *const libc::c_char);
                                                                                        };
                                                                                        {
                                                                                            ( *libcc2rs::cout_unsafe()  ).put(   ' ' as libc::c_char    );
                                                                                        }
                                                                                    };
                                                                                    {
                                                                                        ( *libcc2rs::cout_unsafe()  ).put_c_str((  * f   ) as *const libc::c_char);
                                                                                    }
                                                                                };
                                                                                {
                                                                                    ( *libcc2rs::cout_unsafe()  ).put(   ' ' as libc::c_char    );
                                                                                }
                                                                            };
                                                                            {
                                                                                ( *libcc2rs::cout_unsafe()  ).put( fa  );
                                                                            }
                                                                        };
                                                                        {
                                                                            ( *libcc2rs::cout_unsafe()  ).put( e  );
                                                                        }
                                                                    };
                                                                    {
                                                                        (*libcc2rs::cout_unsafe())
                                                                            .put(
                                                                                ' ' as libc::c_char,
                                                                            );
                                                                    }
                                                                };
                                                                {
                                                                    (*libcc2rs::cout_unsafe())
                                                                        .put(t.tm_year);
                                                                }
                                                            };
                                                            {
                                                                (*libcc2rs::cout_unsafe())
                                                                    .put(' ' as libc::c_char);
                                                            }
                                                        };
                                                        {
                                                            (*libcc2rs::cout_unsafe())
                                                                .put(t.tm_mon);
                                                        }
                                                    };
                                                    {
                                                        (*libcc2rs::cout_unsafe())
                                                            .put(' ' as libc::c_char);
                                                    }
                                                };
                                                {
                                                    (*libcc2rs::cout_unsafe()).put(t.tm_mday);
                                                }
                                            };
                                            {
                                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                            }
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe()).put(t.tm_hour);
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(t.tm_yday);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(t.tm_wday);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_7,) => {
                        (*__tmp_7).put(((i).peek()) as libc::c_char);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                }
            };
        }
    }
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
