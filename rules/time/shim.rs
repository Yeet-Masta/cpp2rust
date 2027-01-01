// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Ptr, Record, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::mem::{offset_of, size_of};
use std::rc::Rc;

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::tm>())]
pub struct Tm {
    #[offset(offset_of!(::libc::tm, tm_sec))]
    pub tm_sec: i32,
    #[offset(offset_of!(::libc::tm, tm_min))]
    pub tm_min: i32,
    #[offset(offset_of!(::libc::tm, tm_hour))]
    pub tm_hour: i32,
    #[offset(offset_of!(::libc::tm, tm_mday))]
    pub tm_mday: i32,
    #[offset(offset_of!(::libc::tm, tm_mon))]
    pub tm_mon: i32,
    #[offset(offset_of!(::libc::tm, tm_year))]
    pub tm_year: i32,
    #[offset(offset_of!(::libc::tm, tm_wday))]
    pub tm_wday: i32,
    #[offset(offset_of!(::libc::tm, tm_yday))]
    pub tm_yday: i32,
    #[offset(offset_of!(::libc::tm, tm_isdst))]
    pub tm_isdst: i32,
    #[offset(offset_of!(::libc::tm, tm_gmtoff))]
    pub tm_gmtoff: i64,
    #[offset(offset_of!(::libc::tm, tm_zone))]
    pub tm_zone: Ptr<i8>,
}

impl Tm {
    pub fn from_zoned(dt: &jiff::Zoned) -> Self {
        #[cfg(target_os = "linux")]
        let zone: &'static [u8] = b"GMT";
        #[cfg(target_os = "macos")]
        let zone: &'static [u8] = b"UTC";
        Tm {
            tm_sec: dt.second() as i32,
            tm_min: dt.minute() as i32,
            tm_hour: dt.hour() as i32,
            tm_mday: dt.day() as i32,
            tm_mon: dt.month() as i32 - 1,
            tm_year: dt.year() as i32 - 1900,
            tm_wday: dt.weekday().to_sunday_zero_offset() as i32,
            tm_yday: dt.day_of_year() as i32 - 1,
            tm_isdst: 0,
            tm_gmtoff: dt.offset().seconds() as i64,
            tm_zone: Ptr::<i8>::from_string_literal(zone),
        }
    }

    fn from_libc(tm: &libc::tm) -> Self {
        Tm {
            tm_sec: tm.tm_sec,
            tm_min: tm.tm_min,
            tm_hour: tm.tm_hour,
            tm_mday: tm.tm_mday,
            tm_mon: tm.tm_mon,
            tm_year: tm.tm_year,
            tm_wday: tm.tm_wday,
            tm_yday: tm.tm_yday,
            tm_isdst: tm.tm_isdst,
            tm_gmtoff: tm.tm_gmtoff,
            tm_zone: if tm.tm_zone.is_null() {
                Ptr::null()
            } else {
                Ptr::alloc_c_str(unsafe { CStr::from_ptr(tm.tm_zone) }.to_bytes())
            },
        }
    }

    // Without the name of the time zone, which no function reads.
    fn to_libc(&self) -> libc::tm {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        tm.tm_sec = self.tm_sec;
        tm.tm_min = self.tm_min;
        tm.tm_hour = self.tm_hour;
        tm.tm_mday = self.tm_mday;
        tm.tm_mon = self.tm_mon;
        tm.tm_year = self.tm_year;
        tm.tm_wday = self.tm_wday;
        tm.tm_yday = self.tm_yday;
        tm.tm_isdst = self.tm_isdst;
        tm.tm_gmtoff = self.tm_gmtoff;
        tm
    }

    pub fn to_civil(&self) -> Result<jiff::civil::DateTime, jiff::Error> {
        jiff::civil::DateTime::new(
            (self.tm_year + 1900) as i16,
            (self.tm_mon + 1) as i8,
            self.tm_mday as i8,
            self.tm_hour as i8,
            self.tm_min as i8,
            self.tm_sec as i8,
            0,
        )
    }
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::timeval>())]
pub struct Timeval {
    #[offset(offset_of!(::libc::timeval, tv_sec))]
    pub tv_sec: i64,
    #[offset(offset_of!(::libc::timeval, tv_usec))]
    pub tv_usec: i64,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::timespec>())]
pub struct Timespec {
    #[offset(offset_of!(::libc::timespec, tv_sec))]
    pub tv_sec: i64,
    #[offset(offset_of!(::libc::timespec, tv_nsec))]
    pub tv_nsec: i64,
}

impl ByteRepr for ::libc::tm {}
impl ByteRepr for ::libc::timeval {}
impl ByteRepr for ::libc::timespec {}
impl ByteRepr for ::libc::timezone {}

crate::constructor::impl_trivial_copy_move!(::libc::tm, ::libc::timeval, ::libc::timespec,);

crate::constructor::impl_default_by_zeroed!(::libc::tm, ::libc::timeval, ::libc::timespec,);

crate::thread::runtime_static! {
    // The object that gmtime and localtime return.
    static BROKEN_DOWN_TIME: crate::Value<Tm> = Rc::new(RefCell::new(Tm::default()));
}

fn broken_down_time(
    time: Ptr<libc::time_t>,
    convert: unsafe extern "C" fn(*const libc::time_t, *mut libc::tm) -> *mut libc::tm,
) -> Ptr<Tm> {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { convert(&time.read(), &mut tm) }.is_null() {
        crate::cpp2rust_errno().write(libc::EOVERFLOW);
        return Ptr::null();
    }
    let result = BROKEN_DOWN_TIME.with(crate::AsPointer::as_pointer);
    result.write(Tm::from_libc(&tm));
    result
}

pub fn c_gmtime(time: Ptr<libc::time_t>) -> Ptr<Tm> {
    broken_down_time(time, libc::gmtime_r)
}

pub fn c_localtime(time: Ptr<libc::time_t>) -> Ptr<Tm> {
    unsafe extern "C" {
        safe fn tzset();
    }
    tzset();
    broken_down_time(time, libc::localtime_r)
}

fn make_time(
    time: Ptr<Tm>,
    convert: unsafe extern "C" fn(*mut libc::tm) -> libc::time_t,
) -> libc::time_t {
    let mut tm = time.with(Tm::to_libc);
    let seconds = unsafe { convert(&mut tm) };
    time.write(Tm::from_libc(&tm));
    seconds
}

pub fn c_mktime(time: Ptr<Tm>) -> libc::time_t {
    make_time(time, libc::mktime)
}

pub fn c_timegm(time: Ptr<Tm>) -> libc::time_t {
    make_time(time, libc::timegm)
}

pub fn c_asctime(time: Ptr<Tm>) -> Ptr<i8> {
    let mut buffer = [0 as libc::c_char; 64];
    let text = unsafe { libc::asctime_r(&time.with(Tm::to_libc), buffer.as_mut_ptr()) };
    if text.is_null() {
        return Ptr::null();
    }
    Ptr::alloc_c_str(unsafe { CStr::from_ptr(text) }.to_bytes())
}

pub fn c_ctime(time: Ptr<libc::time_t>) -> Ptr<i8> {
    c_asctime(c_localtime(time))
}

pub fn c_strptime(string: Ptr<i8>, format: Ptr<i8>, time: Ptr<Tm>) -> Ptr<i8> {
    let text = CString::new(string.to_c_u8_bytes()).unwrap();
    let format = CString::new(format.to_c_u8_bytes()).unwrap();
    let mut tm = time.with(Tm::to_libc);
    let end = unsafe { libc::strptime(text.as_ptr(), format.as_ptr(), &mut tm) };
    if end.is_null() {
        return Ptr::null();
    }
    time.write(Tm::from_libc(&tm));
    string.offset(unsafe { end.offset_from(text.as_ptr()) })
}

/// Moves the text to the buffer of the program.
pub fn c_time_text(text: Ptr<i8>, buffer: Ptr<i8>) -> Ptr<i8> {
    if text.is_null() {
        return text;
    }
    let mut bytes = text.to_c_u8_bytes();
    bytes.push(0);
    text.delete();
    buffer.write_c_bytes(&bytes);
    buffer
}

impl Timespec {
    pub fn to_libc(&self) -> libc::timespec {
        libc::timespec {
            tv_sec: self.tv_sec as _,
            tv_nsec: self.tv_nsec as _,
        }
    }
}

pub fn c_nanosleep(time: Ptr<Timespec>, rest: Ptr<Timespec>) -> i32 {
    let time = time.with(Timespec::to_libc);
    let mut left = time;
    let result = crate::without_foreign_turn(|| unsafe { libc::nanosleep(&time, &mut left) });
    if result != 0 && !rest.is_null() {
        rest.with_mut(|rest| {
            rest.tv_sec = left.tv_sec as _;
            rest.tv_nsec = left.tv_nsec as _;
        });
    }
    result
}

#[cfg(target_os = "linux")]
pub fn c_getdate_r(string: Ptr<i8>, time: Ptr<Tm>) -> i32 {
    let string = CString::new(string.to_c_u8_bytes()).unwrap();
    let mut tm = time.with(Tm::to_libc);
    let error =
        crate::with_foreign_errno(|| unsafe { crate::c_api::getdate_r(string.as_ptr(), &mut tm) });
    time.write(Tm::from_libc(&tm));
    error
}
