extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_time_fields {
    #[offset(0)]
    pub has_half: bool,
    #[offset(1)]
    pub is_afternoon: bool,
    #[offset(2)]
    pub has_century: bool,
    #[offset(3)]
    pub has_short_year: bool,
    #[offset(4)]
    pub has_month: bool,
    #[offset(5)]
    pub has_day: bool,
    #[offset(6)]
    pub has_weekday: bool,
    #[offset(7)]
    pub has_yearday: bool,
    #[offset(8)]
    pub completes: bool,
    #[offset(9)]
    pub week_kind: i8,
    #[offset(12)]
    pub week: i32,
    #[offset(16)]
    pub century: i32,
    #[offset(20)]
    pub short_year: i32,
}
impl std___cpp2rust_time_fields {
    pub fn __add(this: LvalueRef<Self>, mut kind: i8, time: LvalueRef<libcc2rs::Tm>) {
        let this = this.as_pointer();
        let time = time.as_pointer();
        'switch: {
            match { kind as i32 } {
                __v if __v == (('p' as i8) as i32) || __v == (('r' as i8) as i32) => {
                    field!(this, has_half).write(true);
                    field!(this, is_afternoon).write(field!(time, tm_hour).read() >= 12);
                    break 'switch;
                }
                __v if __v == (('I' as i8) as i32) || __v == (('l' as i8) as i32) => {
                    if (field!(this, has_half).read()) && (field!(this, is_afternoon).read()) {
                        field!(time, tm_hour).write((field!(time, tm_hour).read() % 12) + 12);
                    }
                    break 'switch;
                }
                __v if __v == (('C' as i8) as i32) => {
                    field!(this, completes).write(true);
                    field!(this, has_century).write(true);
                    field!(this, century).write((field!(time, tm_year).read() + 1900) / 100);
                    if field!(this, has_short_year).read() {
                        {
                            let __rhs = field!(this, short_year).read();
                            field!(time, tm_year).with_mut(|__v| *__v = *__v + __rhs)
                        };
                    }
                    break 'switch;
                }
                __v if __v == (('y' as i8) as i32) => {
                    field!(this, completes).write(true);
                    field!(this, has_short_year).write(true);
                    field!(this, short_year).write((field!(time, tm_year).read() + 1900) % 100);
                    if field!(this, has_century).read() {
                        field!(time, tm_year).write(
                            ((field!(this, century).read() * 100)
                                + field!(this, short_year).read())
                                - 1900,
                        );
                    }
                    break 'switch;
                }
                __v if __v == (('Y' as i8) as i32) => {
                    field!(this, completes).write(true);
                    break 'switch;
                }
                __v if __v == (('b' as i8) as i32)
                    || __v == (('B' as i8) as i32)
                    || __v == (('h' as i8) as i32)
                    || __v == (('m' as i8) as i32) =>
                {
                    let __rhs = {
                        field!(this, has_month).write(true);
                        field!(this, has_month).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                __v if __v == (('d' as i8) as i32) || __v == (('e' as i8) as i32) => {
                    let __rhs = {
                        field!(this, has_day).write(true);
                        field!(this, has_day).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                __v if __v == (('a' as i8) as i32)
                    || __v == (('A' as i8) as i32)
                    || __v == (('u' as i8) as i32)
                    || __v == (('w' as i8) as i32) =>
                {
                    field!(this, has_weekday).write(true);
                    break 'switch;
                }
                __v if __v == (('j' as i8) as i32) => {
                    field!(this, has_yearday).write(true);
                    break 'switch;
                }
                __v if __v == (('U' as i8) as i32) || __v == (('W' as i8) as i32) => {
                    field!(this, week_kind).write(kind);
                    break 'switch;
                }
                __v if __v == (('D' as i8) as i32)
                    || __v == (('F' as i8) as i32)
                    || __v == (('c' as i8) as i32)
                    || __v == (('x' as i8) as i32) =>
                {
                    let __rhs = {
                        let __rhs = {
                            field!(this, has_day).write(true);
                            field!(this, has_day).read()
                        };
                        field!(this, has_month).write(__rhs);
                        field!(this, has_month).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    pub fn __complete(this: LvalueRef<Self>, time: LvalueRef<libcc2rs::Tm>) {
        let this = this.as_pointer();
        let time = time.as_pointer();
        let mut year: i64 = (field!(time, tm_year).read() as i64) + 1900_i64;
        let mut is_leap: bool = ((year % 4_i64) == 0_i64)
            && (((year % 100_i64) != 0_i64) || ((year % 400_i64) == 0_i64));
        let mut has_date: bool = (field!(this, has_month).read()) && (field!(this, has_day).read());
        if ((field!(this, week_kind).read() as i32) != 0)
            && (field!(this, has_weekday).read())
            && (!(field!(this, has_yearday).read()))
        {
            let mut start: i32 = if (field!(this, week_kind).read() as i32) == (('U' as i8) as i32)
            {
                0
            } else {
                1
            };
            let __rhs = {
                (((7 + start) - ({ std___cpp2rust_time_fields::__weekday(year, 0) })) % 7)
                    + ((field!(this, week).read() - 1) * 7)
            } + { (({ field!(time, tm_wday).read() } - { start }) + 7) % 7 };
            field!(time, tm_yday).write(__rhs);
            field!(this, has_yearday).write(true);
        } else if !(field!(this, completes).read()) {
            return;
        }
        if (!(has_date)) && (field!(this, has_yearday).read()) {
            let mut month: i32 = 0;
            let mut days: i32 = field!(time, tm_yday).read();
            'loop_: while (month < 11)
                && (days >= ({ std___cpp2rust_time_fields::__days_of(month, is_leap) }))
            {
                days -= { std___cpp2rust_time_fields::__days_of(month, is_leap) };
                month.prefix_inc();
            }
            if !(field!(this, has_month).read()) {
                field!(time, tm_mon).write(month);
            }
            if !(field!(this, has_day).read()) {
                field!(time, tm_mday).write(days + 1);
            }
        }
        if (field!(time, tm_mon).read() < 0) || (field!(time, tm_mon).read() > 11) {
            return;
        }
        let mut days: i32 = field!(time, tm_mday).read() - 1;
        {
            let mut month: i32 = 0;
            'loop_: while { month } < { field!(time, tm_mon).read() } {
                'for_body: {
                    days += { std___cpp2rust_time_fields::__days_of(month, is_leap) };
                }
                month.prefix_inc();
            }
        }
        if !(field!(this, has_weekday).read()) {
            let __rhs = { std___cpp2rust_time_fields::__weekday(year, days) };
            field!(time, tm_wday).write(__rhs);
        }
        if !(field!(this, has_yearday).read()) {
            field!(time, tm_yday).write(days);
        }
    }
    pub fn __weekday(mut year: i64, mut yearday: i32) -> i32 {
        let mut before: i64 = year + 399_i64;
        return ((((((before + (before / 4_i64)) - (before / 100_i64)) + (before / 400_i64))
            + 1_i64)
            + (yearday as i64))
            % 7_i64) as i32;
    }
    pub fn __days_of(mut month: i32, mut is_leap: bool) -> i32 {
        return if month == 1 {
            if is_leap { 29 } else { 28 }
        } else {
            31 - (((month == 3) || (month == 5) || (month == 8) || (month == 10)) as i32)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_time_fields {
    fn default() -> Self {
        {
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
                week_kind: 0_i8,
                week: 0,
                century: 0,
                short_year: 0,
            }
        }
    }
}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_get_time {
    #[offset(0)]
    #[byte_size(8)]
    pub time: Ptr<libcc2rs::Tm>,
    #[offset(8)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
}
pub fn get_time_1(mut time: Ptr<libcc2rs::Tm>, mut format: Ptr<i8>) -> std___cpp2rust_get_time {
    return std___cpp2rust_get_time {
        time: (time).clone(),
        format: (format).clone(),
    };
}
pub fn __cpp2rust_skip_spaces_2(stream: LvalueRef<Stream>) {
    let stream = stream.as_pointer();
    'loop_: while ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isspace(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        stream.with_mut(|__v: &mut Stream| __v.get());
    }
}
pub fn __cpp2rust_get_number_3(
    stream: LvalueRef<Stream>,
    mut digits: i32,
    mut min: i32,
    mut max: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_pointer();
    let value = value.as_pointer();
    let mut number: i32 = 0;
    let mut read: i32 = 0;
    'loop_: while (read < digits)
        && ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isdigit(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        if ({
            ({ 10 * number } + {
                stream.with_mut(|__v: &mut Stream| __v.peek()) - (('0' as i8) as i32)
            })
        } > { max })
        {
            return false;
        }
        number = { 10 * number } + {
            stream.with_mut(|__v: &mut Stream| __v.get()) - (('0' as i8) as i32)
        };
        read.prefix_inc();
    }
    if (read == 0) || (number < min) {
        return false;
    }
    value.write(number);
    return true;
}
pub fn __cpp2rust_get_name_4(
    stream: LvalueRef<Stream>,
    mut names: Ptr<Ptr<i8>>,
    mut count: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_pointer();
    let value = value.as_pointer();
    let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_name = DestroyGuard::new(&name);
    'loop_: while ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isalpha(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        {
            let mut __tmp_0 =
                { (libcc2rs::ctype::tolower(stream.with_mut(|__v: &mut Stream| __v.get()))) as i8 };
            name.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_0);
                (*__b0).push(0)
            })
        };
    }
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                let candidate: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (elem!(names, i).read()).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                let _dtor_candidate = DestroyGuard::new(&candidate);
                if {
                    temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ((&(*name.borrow())) == (&(*candidate.borrow())))
                        || ((count != 2)
                            && ((&(*name.borrow()))
                                == (&(*temporary!(
                                    __tmp_1 = Rc::new(RefCell::new({
                                        let mut __tmp1 = (*candidate.borrow())[(0_usize)
                                            ..::std::cmp::min(
                                                (0_usize).saturating_add(3_usize),
                                                (*candidate.borrow()).len().saturating_sub(1),
                                            )]
                                            .to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }))
                                )
                                .upgrade()
                                .deref()))))
                } {
                    value.write(i);
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_time_reader {
    #[offset(0)]
    #[byte_size(8)]
    pub stream: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    pub time: Ptr<libcc2rs::Tm>,
    #[offset(16)]
    pub afternoon: bool,
    #[offset(17)]
    pub half_day: bool,
    #[offset(20)]
    #[byte_size(24)]
    pub fields: std___cpp2rust_time_fields,
}
impl std___cpp2rust_time_reader {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<Stream>,
        time: LvalueRef<libcc2rs::Tm>,
    ) {
        let stream = stream.as_pointer();
        let time = time.as_pointer();
        field!(this, stream).write((stream).clone());
        field!(this, time).write((time).clone());
        field!(this, afternoon).write(false);
        field!(this, half_day).write(false);
        field!(this, fields).write(<std___cpp2rust_time_fields>::default());
    }
    pub fn read(this: LvalueRef<Self>, mut format: Ptr<i8>) -> bool {
        let this = this.as_pointer();
        let value: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((format.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                if libcc2rs::ctype::isspace(((format.read()) as u8) as i32) != 0 {
                    {
                        __cpp2rust_skip_spaces_2(LvalueRef::bind(
                            (field!(this, stream).cloned()).clone(),
                        ))
                    };
                    break 'for_body;
                }
                if ((format.read()) as i32) != (('%' as i8) as i32) {
                    if {
                        libcc2rs::ctype::tolower(
                            field!(this, stream)
                                .cloned()
                                .with_mut(|__v: &mut Stream| __v.peek()),
                        )
                    } != { libcc2rs::ctype::tolower(((format.read()) as u8) as i32) }
                    {
                        return false;
                    }
                    field!(this, stream)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                    break 'for_body;
                }
                format.prefix_inc();
                if (((format.read()) as i32) == (('E' as i8) as i32))
                    || (((format.read()) as i32) == (('O' as i8) as i32))
                {
                    format.prefix_inc();
                }
                let mut good: bool = true;
                switch!(match (format.read()) as i32 {
                    __v if __v == (('a' as i8) as i32) || __v == (('A' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_name_4(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                days_6.with(|v| v.decay()),
                                7,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_wday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('b' as i8) as i32)
                        || __v == (('B' as i8) as i32)
                        || __v == (('h' as i8) as i32) =>
                    {
                        good = {
                            __cpp2rust_get_name_4(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                months_5.with(|v| v.decay()),
                                12,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_mon)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('c' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%a %b %e %T %Y"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('C' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                99,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year)
                                .write({ ((*value.borrow()) * 100) - 1900 });
                        }
                        break;
                    }
                    __v if __v == (('d' as i8) as i32) || __v == (('e' as i8) as i32) => {
                        {
                            __cpp2rust_skip_spaces_2(LvalueRef::bind(
                                (field!(this, stream).cloned()).clone(),
                            ))
                        };
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                31,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_mday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('D' as i8) as i32) || __v == (('x' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%m/%d/%y"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('F' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%Y-%m-%d"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('H' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                23,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_hour)),
                            )
                        };
                        field!(this, half_day).write(false);
                        break;
                    }
                    __v if __v == (('I' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                12,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_hour)
                                .write({ (*value.borrow()) % 12 });
                        }
                        field!(this, half_day).write(true);
                        break;
                    }
                    __v if __v == (('j' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                3,
                                1,
                                366,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_yday)
                                .write({ (*value.borrow()) - 1 });
                        }
                        break;
                    }
                    __v if __v == (('m' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                12,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_mon)
                                .write({ (*value.borrow()) - 1 });
                        }
                        break;
                    }
                    __v if __v == (('M' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                59,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_min)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('n' as i8) as i32) || __v == (('t' as i8) as i32) => {
                        {
                            __cpp2rust_skip_spaces_2(LvalueRef::bind(
                                (field!(this, stream).cloned()).clone(),
                            ))
                        };
                        break;
                    }
                    __v if __v == (('p' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_name_4(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                halves_7.with(|v| v.decay()),
                                2,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        field!(this, afternoon).write({ (*value.borrow()) == 1 });
                        break;
                    }
                    __v if __v == (('r' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%I:%M:%S %p"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('R' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%H:%M"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('S' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                60,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_sec)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('T' as i8) as i32) || __v == (('X' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%H:%M:%S"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('U' as i8) as i32) || __v == (('W' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                53,
                                LvalueRef::bind(field_ptr!(field_ptr!(this, fields), week)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('u' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                1,
                                1,
                                7,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_wday)
                                .write({ (*value.borrow()) % 7 });
                        }
                        break;
                    }
                    __v if __v == (('w' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                1,
                                0,
                                6,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_wday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('y' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                99,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year).write({
                                if (*value.borrow()) < 69 {
                                    (*value.borrow()) + 100
                                } else {
                                    *value.borrow()
                                }
                            });
                        }
                        {
                            let mut i: i32 = 0;
                            'loop_: while (i < 2)
                                && (good)
                                && ((*field!(this, stream).cloned().upgrade().deref()).is_good())
                                && (libcc2rs::ctype::isdigit(
                                    field!(this, stream)
                                        .cloned()
                                        .with_mut(|__v: &mut Stream| __v.peek()),
                                ) != 0)
                            {
                                'for_body: {
                                    let __rhs = { 10 * (*value.borrow()) } + {
                                        field!(this, stream)
                                            .cloned()
                                            .with_mut(|__v: &mut Stream| __v.get())
                                            - (('0' as i8) as i32)
                                    };
                                    (*value.borrow_mut()) = __rhs;
                                    field!(field!(this, time).cloned(), tm_year)
                                        .write({ (*value.borrow()) - 1900 });
                                }
                                i.prefix_inc();
                            }
                        }
                        break;
                    }
                    __v if __v == (('Y' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_3(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                4,
                                0,
                                9999,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year)
                                .write({ (*value.borrow()) - 1900 });
                        }
                        break;
                    }
                    __v if __v == (('%' as i8) as i32) => {
                        good = field!(this, stream)
                            .cloned()
                            .with_mut(|__v: &mut Stream| __v.peek())
                            == (('%' as i8) as i32);
                        field!(this, stream)
                            .cloned()
                            .with_mut(|__v: &mut Stream| __v.get());
                        break;
                    }
                    _ => {
                        good = false;
                    }
                });
                if !(good) {
                    return false;
                }
                if (((format.read()) as i32) != (('I' as i8) as i32))
                    && (((format.read()) as i32) != (('p' as i8) as i32))
                    && (((format.read()) as i32) != (('r' as i8) as i32))
                {
                    {
                        std___cpp2rust_time_fields::__add(
                            LvalueRef::bind(field_ptr!(this, fields)),
                            format.read(),
                            LvalueRef::bind((field!(this, time).cloned()).clone()),
                        )
                    };
                }
            }
            format.prefix_inc();
        }
        return true;
    }
}
pub fn operator_shr_8(
    stream: LvalueRef<Stream>,
    get: LvalueRef<Const<std___cpp2rust_get_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let get = get.const_cast();
    if (*stream.upgrade().deref()).is_good() {
        {
            __cpp2rust_skip_spaces_2(LvalueRef::bind((stream).clone()))
        };
    }
    if !((*stream.upgrade().deref()).is_good()) {
        stream.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        return LvalueRef::bind((stream).clone());
    }
    object!(
        reader,
        std___cpp2rust_time_reader::constructor_1(
            LvalueRef::bind((stream).clone()),
            LvalueRef::bind(field!(get, time).cloned())
        )
    );
    let mut good: bool = {
        std___cpp2rust_time_reader::read(
            LvalueRef::bind(reader.as_pointer()),
            field!(get, format).cloned(),
        )
    };
    if ({ (*reader.borrow()).half_day }) && ({ (*reader.borrow()).afternoon }) {
        {
            field!(field!(get, time).cloned(), tm_hour).with_mut(|__v| *__v = *__v + 12)
        };
    }
    ({
        std___cpp2rust_time_fields::__complete(
            LvalueRef::bind(field_ptr!(reader.as_pointer(), fields)),
            LvalueRef::bind(field!(get, time).cloned()),
        )
    });
    if (*stream.upgrade().deref()).is_good() {
        stream.with_mut(|__v: &mut Stream| __v.peek());
    }
    if !(good) {
        stream.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    }
    return LvalueRef::bind((stream).clone());
}
thread_local!(
    static months_5: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"january"),
        Ptr::<i8>::from_string_literal(b"february"),
        Ptr::<i8>::from_string_literal(b"march"),
        Ptr::<i8>::from_string_literal(b"april"),
        Ptr::<i8>::from_string_literal(b"may"),
        Ptr::<i8>::from_string_literal(b"june"),
        Ptr::<i8>::from_string_literal(b"july"),
        Ptr::<i8>::from_string_literal(b"august"),
        Ptr::<i8>::from_string_literal(b"september"),
        Ptr::<i8>::from_string_literal(b"october"),
        Ptr::<i8>::from_string_literal(b"november"),
        Ptr::<i8>::from_string_literal(b"december"),
    ])));
);
thread_local!(
    static days_6: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"sunday"),
        Ptr::<i8>::from_string_literal(b"monday"),
        Ptr::<i8>::from_string_literal(b"tuesday"),
        Ptr::<i8>::from_string_literal(b"wednesday"),
        Ptr::<i8>::from_string_literal(b"thursday"),
        Ptr::<i8>::from_string_literal(b"friday"),
        Ptr::<i8>::from_string_literal(b"saturday"),
    ])));
);
thread_local!(
    static halves_7: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"am"),
        Ptr::<i8>::from_string_literal(b"pm"),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_3: Value<Box<[ (Value<Ptr< i8 >>, Value<Ptr< i8 >>) ]> > = Rc::new(RefCell::new((0..18).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<(Value<Ptr< i8 >>, Value<Ptr< i8 >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<(Value<Ptr<i8>>, Value<Ptr<i8>>)>> = temporary!(
            __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"240131"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%y%m%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"2024"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%y")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"123"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%y")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"1 2"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d %m")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"99"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"31"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"32"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"60"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%H")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"366"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%j")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"367"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%j")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"5x"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"0"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"00"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"13"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%m")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"012"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%d")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"2024 54 1"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%Y %U %w")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"24 05 3"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%y %U %w")))
                        ),
                        (
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"2024 05"))),
                            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"%Y %U")))
                        ),
                    ])))
                )
                .decay(),
                18
            )))
        );
        let __begin1: Value<Ptr<(Value<Ptr<i8>>, Value<Ptr<i8>>)>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<(Value<Ptr<i8>>, Value<Ptr<i8>>)>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(__decomp_9, (Value<Ptr<i8>>, Value<Ptr<i8>>), |__decomp_9| {
                Constructor::construct(
                    __decomp_9.clone(),
                    (({ (*__begin1.borrow()).clone() }).bind_lvalue_const(),),
                )
            });
            let s: Ptr<Ptr<i8>> = { (*__decomp_9.borrow()).get_value::<0>().as_pointer() };
            let f: Ptr<Ptr<i8>> = { (*__decomp_9.borrow()).get_value::<1>().as_pointer() };
            let t: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
            let i: Value<Stream> = Rc::new(RefCell::new({
                temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Stream::from_bytes(
                    string_bytes(
                        &(*temporary!(
                            __tmp_4 = Rc::new(RefCell::new({
                                let mut __bytes = (s.read()).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )
                        .upgrade()
                        .deref()),
                    ),
                    (Stream::IN) | Stream::IN,
                )
            }));
            let _dtor_i = DestroyGuard::new(&i);
            {
                temporary!(__tmp_5: Value<std___cpp2rust_get_time > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_5 = Rc::new(RefCell::new({ get_time_1(t.as_pointer(), f.read(),) }))
                    );
                    operator_shr_8(
                        LvalueRef::bind(i.as_pointer()),
                        LvalueRef::bind(__tmp_5.as_pointer()),
                    )
                }
            };
            let mut fa: bool = (*i.borrow()).is_failed();
            let mut e: bool = (*i.borrow()).is_eof();
            (*i.borrow_mut()).clear(Stream::GOOD);
            {
                match (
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
                                                                                            {
                                                                                                let mut __tmp_7 = {  s.read()   };
                                                                                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_7 )));
                                                                                            };
                                                                                            {
                                                                                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));
                                                                                            }
                                                                                        };
                                                                                        {
                                                                                            let mut
                                                                                            __tmp_8 = {
                                                                                                f.read()
                                                                                            };
                                                                                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_8 )));
                                                                                        }
                                                                                    };
                                                                                    {
                                                                                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));
                                                                                    }
                                                                                };
                                                                                {
                                                                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put( fa  ));
                                                                                }
                                                                            };
                                                                            {
                                                                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put( e  ));
                                                                            }
                                                                        };
                                                                        {
                                                                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));
                                                                        }
                                                                    };
                                                                    {
                                                                        let mut __tmp_9 = {
                                                                            {
                                                                                (*t.borrow())
                                                                                    .tm_year
                                                                            }
                                                                        };
                                                                        libcc2rs::cout().with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put(__tmp_9)
                                                                            },
                                                                        );
                                                                    }
                                                                };
                                                                {
                                                                    libcc2rs::cout().with_mut(
                                                                        |__v: &mut Stream| {
                                                                            __v.put(' ' as i8)
                                                                        },
                                                                    );
                                                                }
                                                            };
                                                            {
                                                                let mut __tmp_10 =
                                                                    { { (*t.borrow()).tm_mon } };
                                                                libcc2rs::cout().with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put(__tmp_10)
                                                                    },
                                                                );
                                                            }
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(' ' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        let mut __tmp_11 =
                                                            { { (*t.borrow()).tm_mday } };
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| __v.put(__tmp_11),
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put(' ' as i8),
                                                    );
                                                }
                                            };
                                            {
                                                let mut __tmp_12 = { { (*t.borrow()).tm_hour } };
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                        }
                                    };
                                    {
                                        let mut __tmp_13 = { { (*t.borrow()).tm_yday } };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                                    }
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                            {
                                let mut __tmp_14 = { { (*t.borrow()).tm_wday } };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            libcc2rs::cout()
                        }
                    },
                    { ((*i.borrow_mut()).peek()) as i8 },
                ) {
                    (__tmp_6, mut __tmp_15) => {
                        __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
