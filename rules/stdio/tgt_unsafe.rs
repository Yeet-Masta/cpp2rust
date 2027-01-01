// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> *mut ::libc::FILE {
    std::ptr::null_mut()
}

fn t2() -> ::libc::FILE {
    unimplemented!()
}

unsafe fn f1(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut ::libc::FILE {
    libc::fopen(a0, a1)
}

unsafe fn f2(a0: *mut ::libc::FILE) -> i32 {
    libc::fclose(a0)
}

unsafe fn f3(a0: *mut ::libc::FILE) -> i64 {
    libc::ftell(a0) as i64
}

unsafe fn f4(a0: *mut ::libc::FILE, a1: i64, a2: i32) -> i32 {
    libc::fseek(a0, a1 as ::libc::c_long, a2)
}

unsafe fn f5(a0: *mut ::libc::c_void, a1: usize, a2: usize, a3: *mut ::libc::FILE) -> usize {
    c_fread(a0, a1, a2, a3)
}

unsafe fn f6(a0: *const ::libc::c_void, a1: usize, a2: usize, a3: *mut ::libc::FILE) -> usize {
    c_fwrite(a0, a1, a2, a3)
}

unsafe fn f7(a0: *mut ::libc::FILE) -> i32 {
    libc::fflush(a0)
}

unsafe fn f8() -> *mut ::libc::FILE {
    c_stdout()
}

unsafe fn f9() -> *mut ::libc::FILE {
    c_stderr()
}

unsafe fn f10() -> *mut ::libc::FILE {
    c_stdin()
}

unsafe fn f11(a0: i32, a1: *mut ::libc::FILE) -> i32 {
    libc::fputc(a0, a1)
}

unsafe fn f12(a0: *const libc::c_char, a1: *mut ::libc::FILE) -> i32 {
    libc::fputs(a0, a1)
}

unsafe fn f13(a0: *const libc::c_char) -> i32 {
    libc::puts(a0)
}

unsafe fn f14(a0: *mut ::libc::FILE) -> i32 {
    libc::fileno(a0)
}

unsafe fn f15(a0: *mut ::libc::FILE) -> i32 {
    libc::ferror(a0)
}

unsafe fn f16(a0: *mut ::libc::FILE) -> i32 {
    libc::feof(a0)
}

unsafe fn f17(a0: *mut libc::c_char, a1: i32, a2: *mut ::libc::FILE) -> *mut libc::c_char {
    libc::fgets(a0, a1, a2)
}

unsafe fn f18(
    a0: *const libc::c_char,
    a1: *const libc::c_char,
    a2: *mut ::libc::FILE,
) -> *mut ::libc::FILE {
    libc::freopen(a0, a1, a2)
}

unsafe fn f19(a0: *mut ::libc::FILE, a1: i64, a2: i32) -> i32 {
    libc::fseeko(a0, a1 as ::libc::off_t, a2)
}

unsafe fn f20(a0: i32, a1: *const libc::c_char) -> *mut ::libc::FILE {
    libc::fdopen(a0, a1)
}

unsafe extern "C" {
    fn f21(a0: *mut libc::c_char, a1: usize, a2: *const libc::c_char, ...) -> i32;
}

unsafe fn f22(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::rename(a0, a1)
}

unsafe fn f23(a0: *mut ::libc::FILE) -> i32 {
    libc::fgetc(a0)
}

unsafe fn f24(a0: *mut ::libc::FILE, a1: *mut libc::c_char, a2: i32, a3: usize) -> i32 {
    libc::setvbuf(a0, a1, a2, a3)
}

fn f25() -> i32 {
    ::libc::SEEK_SET
}

fn f26() -> i32 {
    ::libc::SEEK_CUR
}

fn f27() -> i32 {
    ::libc::SEEK_END
}

unsafe extern "C" {
    fn f28(a0: *mut ::libc::FILE, a1: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f29(a0: *const libc::c_char, ...) -> i32;
}

unsafe fn f30(a0: *const libc::c_char) -> i32 {
    libc::remove(a0)
}

unsafe fn f31(a0: *mut ::libc::FILE) -> i32 {
    libc::fgetc(a0)
}

unsafe fn f32() -> i32 {
    libc::getchar()
}

unsafe fn f33(a0: i32, a1: *mut ::libc::FILE) -> i32 {
    libc::ungetc(a0, a1)
}

unsafe fn f34(a0: i32, a1: *mut ::libc::FILE) -> i32 {
    libc::fputc(a0, a1)
}

unsafe fn f35(a0: i32) -> i32 {
    libc::putchar(a0)
}

unsafe fn f36(a0: *mut ::libc::FILE) {
    libc::rewind(a0)
}

unsafe fn f37(a0: *mut ::libc::FILE) {
    libc::clearerr(a0)
}

unsafe fn f38(a0: *mut ::libc::FILE, a1: *mut ::libc::fpos_t) -> i32 {
    libc::fgetpos(a0, a1)
}

unsafe fn f39(a0: *mut ::libc::FILE, a1: *const ::libc::fpos_t) -> i32 {
    libc::fsetpos(a0, a1)
}

unsafe fn f40() -> *mut ::libc::FILE {
    libc::tmpfile()
}

unsafe fn f41(a0: *mut ::libc::FILE, a1: *mut libc::c_char) {
    libc::setbuf(a0, a1)
}

unsafe fn f42(a0: *const libc::c_char) {
    libc::perror(a0)
}

unsafe fn f43(a0: *mut *mut libc::c_char, a1: *mut usize, a2: *mut ::libc::FILE) -> isize {
    libc::getline(a0, a1, a2)
}

unsafe fn f44(a0: *mut *mut libc::c_char, a1: *mut usize, a2: i32, a3: *mut ::libc::FILE) -> isize {
    libcc2rs::c_api::getdelim(a0, a1, a2, a3)
}

unsafe fn f45(a0: *mut ::libc::FILE) -> i64 {
    libc::ftell(a0)
}

unsafe fn f46(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut ::libc::FILE {
    libc::popen(a0, a1)
}

unsafe fn f47(a0: *mut ::libc::FILE) -> i32 {
    libc::pclose(a0)
}

unsafe fn f48(a0: *const libc::c_char, a1: *mut ::libc::FILE) -> i32 {
    libc::fputs(a0, a1)
}

unsafe extern "C" {
    fn f49(a0: i32, a1: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f50(a0: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f51(a0: *mut ::libc::FILE, a1: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f52(a0: *const libc::c_char, a1: *const libc::c_char, ...) -> i32;
}

unsafe fn f53(a0: *const libc::c_char, a1: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vprintf(a0, a1)
}

unsafe fn f54(a0: *mut ::libc::FILE, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vfprintf(a0, a1, a2)
}

unsafe fn f55(a0: *mut libc::c_char, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vsprintf(a0, a1, a2)
}

unsafe fn f56(a0: *mut libc::c_char, a1: usize, a2: *const libc::c_char, a3: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vsnprintf(a0, a1, a2, a3)
}

unsafe fn f57(a0: i32, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vdprintf(a0, a1, a2)
}

unsafe fn f58(a0: *mut *mut libc::c_char, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vasprintf(a0, a1, a2)
}

unsafe extern "C" {
    fn f59(a0: *mut *mut libc::c_char, a1: *const libc::c_char, ...) -> i32;
}

unsafe fn f60(a0: *const libc::c_char, a1: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vscanf(a0, a1)
}

unsafe fn f61(a0: *mut ::libc::FILE, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vfscanf(a0, a1, a2)
}

unsafe fn f62(a0: *const libc::c_char, a1: *const libc::c_char, a2: *const VaArg) -> i32 {
    libcc2rs::unsafe_va::vsscanf(a0, a1, a2)
}

unsafe fn t3() -> ::libc::fpos_t {
    std::mem::zeroed()
}

fn t4() -> ::libc::FILE {
    unimplemented!()
}

unsafe extern "C" {
    fn f63(a0: *mut libc::c_char, a1: *const libc::c_char, ...) -> i32;
}

unsafe extern "C" {
    fn f64(a0: *mut ::libc::c_void, a1: usize, a2: *const libc::c_char) -> *mut ::libc::FILE;
    fn f65(a0: *mut *mut libc::c_char, a1: *mut usize) -> *mut ::libc::FILE;
}

#[cfg(target_os = "linux")]
unsafe fn t5() -> ::libc::fpos64_t {
    std::mem::zeroed()
}

#[cfg(target_os = "linux")]
unsafe fn f81(a0: *mut ::libc::FILE, a1: *mut ::libc::fpos64_t) -> i32 {
    libc::fgetpos64(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f82(a0: *mut ::libc::FILE, a1: *const ::libc::fpos64_t) -> i32 {
    libc::fsetpos64(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f83(
    a0: *mut ::libc::c_void,
    a1: *const libc::c_char,
    a2: Option<unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize>,
    a3: Option<unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize>,
    a4: Option<unsafe fn(*mut ::libc::c_void, *mut i64, i32) -> i32>,
    a5: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
) -> *mut ::libc::FILE {
    libcc2rs::fopencookie(
        a0,
        a1,
        libcc2rs::CookieFunctions {
            read: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize>,
                Option<
                    unsafe extern "C" fn(*mut ::libc::c_void, *mut libc::c_char, usize) -> isize,
                >,
            >(a2),
            write: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize>,
                Option<
                    unsafe extern "C" fn(*mut ::libc::c_void, *const libc::c_char, usize) -> isize,
                >,
            >(a3),
            seek: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void, *mut i64, i32) -> i32>,
                Option<unsafe extern "C" fn(*mut ::libc::c_void, *mut i64, i32) -> i32>,
            >(a4),
            close: std::mem::transmute::<
                Option<unsafe fn(*mut ::libc::c_void) -> i32>,
                Option<unsafe extern "C" fn(*mut ::libc::c_void) -> i32>,
            >(a5),
        },
    )
}
