// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Stream {
    Stream::closed()
}

fn t2() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t3() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t4() -> Stream {
    Stream::closed()
}

fn t5() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t6() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t7() -> Stream {
    Stream::closed()
}

fn t8() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t9() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t10() -> Stream {
    Stream::closed()
}

fn t11() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t12() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t13() -> Stream {
    Stream::closed()
}

fn t14() -> *mut Stream {
    ::std::ptr::null_mut()
}

fn t15() -> *mut Stream {
    ::std::ptr::null_mut()
}

#[cfg(target_os = "linux")]
fn t20() -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn t21() -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn t22() -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn t23() -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn t24() -> i64 {
    0
}

unsafe fn f1() -> *mut Stream {
    libcc2rs::cout_unsafe()
}

unsafe fn f2() -> *mut Stream {
    libcc2rs::cerr_unsafe()
}

unsafe fn f3() -> *mut Stream {
    libcc2rs::clog_unsafe()
}

unsafe fn f4() -> *mut Stream {
    libcc2rs::cin_unsafe()
}

fn f5(a0: &mut Stream, a1: bool) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f6(a0: &mut Stream, a1: i16) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f7(a0: &mut Stream, a1: u16) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f8(a0: &mut Stream, a1: i32) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f9(a0: &mut Stream, a1: u32) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f10(a0: &mut Stream, a1: i64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f11(a0: &mut Stream, a1: u64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f12(a0: &mut Stream, a1: i64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f13(a0: &mut Stream, a1: u64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f14(a0: &mut Stream, a1: f32) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f15(a0: &mut Stream, a1: f64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f16(a0: &mut Stream, a1: f64) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f17(a0: &mut Stream, a1: libc::c_char) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f18(a0: &mut Stream, a1: i8) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f19(a0: &mut Stream, a1: u8) -> &mut Stream {
    a0.put(a1);
    a0
}

unsafe fn f20(a0: &mut Stream, a1: *const libc::c_char) -> &mut Stream {
    a0.put_str(::std::ffi::CStr::from_ptr(a1 as *const libc::c_char).to_bytes());
    a0
}

unsafe fn f21(a0: &mut Stream, a1: *const i8) -> &mut Stream {
    a0.put_str(::std::ffi::CStr::from_ptr(a1 as *const libc::c_char).to_bytes());
    a0
}

unsafe fn f22(a0: &mut Stream, a1: *const u8) -> &mut Stream {
    a0.put_str(::std::ffi::CStr::from_ptr(a1 as *const libc::c_char).to_bytes());
    a0
}

fn f23(a0: &mut Stream, a1: *const libc::c_void) -> &mut Stream {
    a0.put_address(a1 as usize);
    a0
}

fn f24<'a>(a0: &'a mut Stream, a1: &Vec<libc::c_char>) -> &'a mut Stream {
    a0.put_str(&string_bytes(a1));
    a0
}

fn f25(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::HEX, Stream::BASEFIELD);
    a0
}

fn f26(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::DEC, Stream::BASEFIELD);
    a0
}

fn f27(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::OCT, Stream::BASEFIELD);
    a0
}

fn f28(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::FIXED, Stream::FLOATFIELD);
    a0
}

fn f29(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SCIENTIFIC, Stream::FLOATFIELD);
    a0
}

fn f30(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::FLOATFIELD, Stream::FLOATFIELD);
    a0
}

fn f31(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::FLOATFIELD);
    a0
}

fn f32(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::LEFT, Stream::ADJUSTFIELD);
    a0
}

fn f33(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::RIGHT, Stream::ADJUSTFIELD);
    a0
}

fn f34(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::INTERNAL, Stream::ADJUSTFIELD);
    a0
}

fn f35(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA);
    a0
}

fn f36(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::BOOLALPHA);
    a0
}

fn f37(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWPOS, Stream::SHOWPOS);
    a0
}

fn f38(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWPOS);
    a0
}

fn f39(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWBASE, Stream::SHOWBASE);
    a0
}

fn f40(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWBASE);
    a0
}

fn f41(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWPOINT, Stream::SHOWPOINT);
    a0
}

fn f42(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWPOINT);
    a0
}

fn f43(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::UPPERCASE, Stream::UPPERCASE);
    a0
}

fn f44(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::UPPERCASE);
    a0
}

fn f45(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SKIPWS, Stream::SKIPWS);
    a0
}

fn f46(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SKIPWS);
    a0
}

fn f47(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::UNITBUF, Stream::UNITBUF);
    a0
}

fn f48(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::UNITBUF);
    a0
}

fn f49(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::HEX, Stream::BASEFIELD);
    a0
}

fn f50(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::DEC, Stream::BASEFIELD);
    a0
}

fn f51(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::OCT, Stream::BASEFIELD);
    a0
}

fn f52(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::FIXED, Stream::FLOATFIELD);
    a0
}

fn f53(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SCIENTIFIC, Stream::FLOATFIELD);
    a0
}

fn f54(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::FLOATFIELD, Stream::FLOATFIELD);
    a0
}

fn f55(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::FLOATFIELD);
    a0
}

fn f56(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::LEFT, Stream::ADJUSTFIELD);
    a0
}

fn f57(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::RIGHT, Stream::ADJUSTFIELD);
    a0
}

fn f58(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::INTERNAL, Stream::ADJUSTFIELD);
    a0
}

fn f59(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA);
    a0
}

fn f60(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::BOOLALPHA);
    a0
}

fn f61(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWPOS, Stream::SHOWPOS);
    a0
}

fn f62(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWPOS);
    a0
}

fn f63(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWBASE, Stream::SHOWBASE);
    a0
}

fn f64(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWBASE);
    a0
}

fn f65(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SHOWPOINT, Stream::SHOWPOINT);
    a0
}

fn f66(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SHOWPOINT);
    a0
}

fn f67(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::UPPERCASE, Stream::UPPERCASE);
    a0
}

fn f68(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::UPPERCASE);
    a0
}

fn f69(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::SKIPWS, Stream::SKIPWS);
    a0
}

fn f70(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::SKIPWS);
    a0
}

fn f71(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(Stream::UNITBUF, Stream::UNITBUF);
    a0
}

fn f72(a0: &mut Stream) -> &mut Stream {
    a0.with_flags(0, Stream::UNITBUF);
    a0
}

fn f73(a0: &mut Stream) -> &mut Stream {
    a0.endl();
    a0
}

fn f74(a0: &mut Stream) -> &mut Stream {
    a0.flush();
    a0
}

fn f75(a0: &mut Stream) -> &mut Stream {
    a0.write_bytes(b"\0");
    a0
}

fn f76(a0: &mut Stream) -> &mut Stream {
    a0.endl();
    a0
}

fn f77(a0: &mut Stream) -> &mut Stream {
    a0.skip_whitespace();
    a0
}

fn f78<'a>(a0: &'a mut Stream, a1: &mut bool) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f79<'a>(a0: &'a mut Stream, a1: &mut i16) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f80<'a>(a0: &'a mut Stream, a1: &mut u16) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f81<'a>(a0: &'a mut Stream, a1: &mut i32) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f82<'a>(a0: &'a mut Stream, a1: &mut u32) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f83<'a>(a0: &'a mut Stream, a1: &mut i64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f84<'a>(a0: &'a mut Stream, a1: &mut u64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f85<'a>(a0: &'a mut Stream, a1: &mut i64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f86<'a>(a0: &'a mut Stream, a1: &mut u64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f87<'a>(a0: &'a mut Stream, a1: &mut f32) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f88<'a>(a0: &'a mut Stream, a1: &mut f64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f89<'a>(a0: &'a mut Stream, a1: &mut f64) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f90<'a>(a0: &'a mut Stream, a1: &mut libc::c_char) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f91<'a>(a0: &'a mut Stream, a1: &mut i8) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f92<'a>(a0: &'a mut Stream, a1: &mut u8) -> &'a mut Stream {
    a0.extract(a1);
    a0
}

fn f93<'a>(a0: &'a mut Stream, a1: &mut Vec<libc::c_char>) -> &'a mut Stream {
    a0.extract_string(a1);
    a0
}

fn f94<'a>(a0: &'a mut Stream, a1: &mut Vec<libc::c_char>) -> &'a mut Stream {
    a0.get_line(a1, b'\n');
    a0
}

fn f95<'a>(a0: &'a mut Stream, a1: &mut Vec<libc::c_char>, a2: libc::c_char) -> &'a mut Stream {
    a0.get_line(a1, a2 as u8);
    a0
}

fn f96(a0: &mut Stream, a1: libc::c_char) -> &mut Stream {
    a0.write_bytes(&[a1 as u8]);
    a0
}

unsafe fn f97(a0: &mut Stream, a1: *const libc::c_char, a2: i64) -> &mut Stream {
    a0.write_bytes(::std::slice::from_raw_parts(a1 as *const u8, a2 as usize));
    a0
}

fn f98(a0: &mut Stream) -> &mut Stream {
    a0.flush();
    a0
}

fn f99(a0: &mut Stream) -> i32 {
    a0.get()
}

fn f100<'a>(a0: &'a mut Stream, a1: &mut libc::c_char) -> &'a mut Stream {
    a0.get_char(a1);
    a0
}

fn f101(a0: &mut Stream) -> i32 {
    a0.peek()
}

fn f102(a0: &mut Stream) -> &mut Stream {
    a0.unget();
    a0
}

fn f103(a0: &mut Stream, a1: libc::c_char) -> &mut Stream {
    a0.putback(a1 as u8);
    a0
}

fn f104(a0: &mut Stream, a1: i64, a2: i32) -> &mut Stream {
    a0.ignore(a1, a2);
    a0
}

fn f189(a0: &mut Stream) -> &mut Stream {
    a0.ignore(1, -1);
    a0
}

fn f190(a0: &mut Stream, a1: i64) -> &mut Stream {
    a0.ignore(a1, -1);
    a0
}

unsafe fn f105(a0: &mut Stream, a1: *mut libc::c_char, a2: i64) -> &mut Stream {
    let __line = a0.bounded_line(a2, b'\n', true);
    ::std::ptr::copy_nonoverlapping(__line.as_ptr() as *const libc::c_char, a1, __line.len());
    *a1.add(__line.len()) = 0;
    a0
}

unsafe fn f106(a0: &mut Stream, a1: *mut libc::c_char, a2: i64, a3: libc::c_char) -> &mut Stream {
    let __line = a0.bounded_line(a2, a3 as u8, true);
    ::std::ptr::copy_nonoverlapping(__line.as_ptr() as *const libc::c_char, a1, __line.len());
    *a1.add(__line.len()) = 0;
    a0
}

unsafe fn f107(a0: &mut Stream, a1: *mut libc::c_char, a2: i64) -> &mut Stream {
    let __line = a0.bounded_line(a2, b'\n', false);
    ::std::ptr::copy_nonoverlapping(__line.as_ptr() as *const libc::c_char, a1, __line.len());
    *a1.add(__line.len()) = 0;
    a0
}

unsafe fn f108(a0: &mut Stream, a1: *mut libc::c_char, a2: i64, a3: libc::c_char) -> &mut Stream {
    let __line = a0.bounded_line(a2, a3 as u8, false);
    ::std::ptr::copy_nonoverlapping(__line.as_ptr() as *const libc::c_char, a1, __line.len());
    *a1.add(__line.len()) = 0;
    a0
}

unsafe fn f109(a0: &mut Stream, a1: *mut libc::c_char, a2: i64) -> &mut Stream {
    let __bytes = a0.read_bytes(a2 as usize);
    ::std::ptr::copy_nonoverlapping(__bytes.as_ptr() as *const libc::c_char, a1, __bytes.len());
    a0
}

fn f110(a0: &Stream) -> i64 {
    a0.count()
}

fn f111(a0: &Stream) -> bool {
    a0.is_good()
}

fn f112(a0: &Stream) -> bool {
    a0.is_eof()
}

fn f113(a0: &Stream) -> bool {
    a0.is_failed()
}

fn f114(a0: &Stream) -> bool {
    a0.state() & Stream::BAD != 0
}

fn f115(a0: &Stream) -> bool {
    !a0.is_failed()
}

fn f116(a0: &Stream) -> bool {
    a0.is_failed()
}

fn f117(a0: &Stream) -> libc::c_char {
    a0.fill() as libc::c_char
}

fn f118(a0: &mut Stream, a1: libc::c_char) -> libc::c_char {
    a0.set_fill(a1 as u8) as libc::c_char
}

fn f119(a0: &Stream) -> i64 {
    a0.width()
}

fn f120(a0: &mut Stream, a1: i64) -> i64 {
    a0.set_width(a1)
}

fn f121(a0: &Stream) -> i64 {
    a0.precision()
}

fn f122(a0: &mut Stream, a1: i64) -> i64 {
    a0.set_precision(a1)
}

fn f123(a0: bool) -> bool {
    a0
}

fn f124(a0: &Stream, a1: *mut Stream) -> *mut Stream {
    a1
}

#[cfg(target_os = "linux")]
fn f125() -> i32 {
    Stream::APP
}

#[cfg(target_os = "linux")]
fn f126() -> i32 {
    Stream::ATE
}

#[cfg(target_os = "linux")]
fn f127() -> i32 {
    Stream::BINARY
}

#[cfg(target_os = "linux")]
fn f128() -> i32 {
    Stream::IN
}

#[cfg(target_os = "linux")]
fn f129() -> i32 {
    Stream::OUT
}

#[cfg(target_os = "linux")]
fn f130() -> i32 {
    Stream::TRUNC
}

#[cfg(target_os = "linux")]
fn f131(a0: i32, a1: i32) -> i32 {
    a0 | a1
}

#[cfg(target_os = "linux")]
fn f132(a0: i32, a1: i32) -> i32 {
    a0 & a1
}

#[cfg(target_os = "linux")]
fn f133(a0: i32) -> i32 {
    !a0
}

#[cfg(target_os = "linux")]
fn f134(a0: &mut i32, a1: i32) -> &mut i32 {
    *a0 |= a1;
    a0
}

#[cfg(target_os = "linux")]
fn f135() -> i32 {
    Stream::GOOD
}

#[cfg(target_os = "linux")]
fn f136() -> i32 {
    Stream::BAD
}

#[cfg(target_os = "linux")]
fn f137() -> i32 {
    Stream::EOF
}

#[cfg(target_os = "linux")]
fn f138() -> i32 {
    Stream::FAIL
}

#[cfg(target_os = "linux")]
fn f139(a0: i32, a1: i32) -> i32 {
    a0 | a1
}

#[cfg(target_os = "linux")]
fn f140(a0: i32, a1: i32) -> i32 {
    a0 & a1
}

#[cfg(target_os = "linux")]
fn f141(a0: i32) -> i32 {
    !a0
}

#[cfg(target_os = "linux")]
fn f142(a0: &mut i32, a1: i32) -> &mut i32 {
    *a0 |= a1;
    a0
}

#[cfg(target_os = "linux")]
fn f143() -> i32 {
    Stream::BOOLALPHA
}

#[cfg(target_os = "linux")]
fn f144() -> i32 {
    Stream::DEC
}

#[cfg(target_os = "linux")]
fn f145() -> i32 {
    Stream::FIXED
}

#[cfg(target_os = "linux")]
fn f146() -> i32 {
    Stream::HEX
}

#[cfg(target_os = "linux")]
fn f147() -> i32 {
    Stream::INTERNAL
}

#[cfg(target_os = "linux")]
fn f148() -> i32 {
    Stream::LEFT
}

#[cfg(target_os = "linux")]
fn f149() -> i32 {
    Stream::OCT
}

#[cfg(target_os = "linux")]
fn f150() -> i32 {
    Stream::RIGHT
}

#[cfg(target_os = "linux")]
fn f151() -> i32 {
    Stream::SCIENTIFIC
}

#[cfg(target_os = "linux")]
fn f152() -> i32 {
    Stream::SHOWBASE
}

#[cfg(target_os = "linux")]
fn f153() -> i32 {
    Stream::SHOWPOINT
}

#[cfg(target_os = "linux")]
fn f154() -> i32 {
    Stream::SHOWPOS
}

#[cfg(target_os = "linux")]
fn f155() -> i32 {
    Stream::SKIPWS
}

#[cfg(target_os = "linux")]
fn f156() -> i32 {
    Stream::UNITBUF
}

#[cfg(target_os = "linux")]
fn f157() -> i32 {
    Stream::UPPERCASE
}

#[cfg(target_os = "linux")]
fn f158() -> i32 {
    Stream::ADJUSTFIELD
}

#[cfg(target_os = "linux")]
fn f159() -> i32 {
    Stream::BASEFIELD
}

#[cfg(target_os = "linux")]
fn f160() -> i32 {
    Stream::FLOATFIELD
}

#[cfg(target_os = "linux")]
fn f161(a0: i32, a1: i32) -> i32 {
    a0 | a1
}

#[cfg(target_os = "linux")]
fn f162(a0: i32, a1: i32) -> i32 {
    a0 & a1
}

#[cfg(target_os = "linux")]
fn f163(a0: i32) -> i32 {
    !a0
}

#[cfg(target_os = "linux")]
fn f164(a0: &mut i32, a1: i32) -> &mut i32 {
    *a0 |= a1;
    a0
}

#[cfg(target_os = "linux")]
fn f165() -> i32 {
    0
}

#[cfg(target_os = "linux")]
fn f166() -> i32 {
    1
}

#[cfg(target_os = "linux")]
fn f167() -> i32 {
    2
}

#[cfg(target_os = "linux")]
fn f168(a0: &mut Stream, a1: i32) {
    a0.set_state(a1)
}

#[cfg(target_os = "linux")]
fn f169(a0: &mut Stream, a1: i32) {
    a0.clear(a1)
}

#[cfg(target_os = "linux")]
fn f170(a0: &Stream) -> i32 {
    a0.state()
}

#[cfg(target_os = "linux")]
fn f171(a0: &Stream) -> i32 {
    a0.flags()
}

#[cfg(target_os = "linux")]
fn f172(a0: &mut Stream, a1: i32) -> i32 {
    a0.set_flags(a1, !0)
}

#[cfg(target_os = "linux")]
fn f173(a0: &mut Stream, a1: i32) -> i32 {
    a0.set_flags(a1, a1)
}

#[cfg(target_os = "linux")]
fn f174(a0: &mut Stream, a1: i32, a2: i32) -> i32 {
    a0.set_flags(a1, a2)
}

#[cfg(target_os = "linux")]
fn f175(a0: &mut Stream, a1: i32) {
    a0.set_flags(0, a1);
}

#[cfg(target_os = "linux")]
fn f176(a0: &mut Stream, a1: i64, a2: i32) -> &mut Stream {
    a0.seek_read(a1, a2);
    a0
}

#[cfg(target_os = "linux")]
fn f177(a0: &mut Stream, a1: i64, a2: i32) -> &mut Stream {
    a0.seek_write(a1, a2);
    a0
}

#[cfg(target_os = "linux")]
fn f178(a0: &mut Stream) -> i64 {
    a0.read_position()
}

#[cfg(target_os = "linux")]
fn f179(a0: &mut Stream) -> i64 {
    a0.write_position()
}

#[cfg(target_os = "linux")]
fn f180(a0: &mut Stream, a1: i64) -> &mut Stream {
    a0.seek_read(a1, 0);
    a0
}

#[cfg(target_os = "linux")]
fn f181(a0: &mut Stream, a1: i64) -> &mut Stream {
    a0.seek_write(a1, 0);
    a0
}

#[cfg(target_os = "linux")]
fn f182(a0: i64) -> i64 {
    a0
}

#[cfg(target_os = "linux")]
fn f183() -> i64 {
    0
}

#[cfg(target_os = "linux")]
fn f184(a0: i64) -> i64 {
    a0
}

#[cfg(target_os = "linux")]
fn f185(a0: i64, a1: i64) -> i64 {
    a0 - a1
}

#[cfg(target_os = "linux")]
fn f186(a0: i64, a1: i64) -> i64 {
    a0 + a1
}

#[cfg(target_os = "linux")]
fn f187(a0: i64, a1: i64) -> i64 {
    a0 - a1
}

#[cfg(target_os = "linux")]
fn f188(a0: i64, a1: i64) -> bool {
    a0 == a1
}
