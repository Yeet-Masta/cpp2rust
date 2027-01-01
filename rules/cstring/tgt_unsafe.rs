// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn f1(a0: *mut u8, a1: *const u8, a2: usize) -> *mut u8 {
    if a2 != 0 {
        ::std::ptr::copy_nonoverlapping(a1, a0, a2)
    }
    a0
}

unsafe fn f2(a0: *mut u8, a1: i32, a2: usize) -> *mut u8 {
    let byte_0 = a0 as *mut u8;
    for offset in 0..a2 {
        *byte_0.offset(offset as isize) = a1 as u8;
    }
    a0
}

unsafe fn f3(a0: *const u8, a1: *const u8, a2: usize) -> i32 {
    let sa = core::slice::from_raw_parts(a0 as *const u8, a2);
    let sb = core::slice::from_raw_parts(a1 as *const u8, a2);
    let mut diff = 0_i32;
    for (x, y) in sa.iter().zip(sb.iter()) {
        if x != y {
            diff = (*x as i32) - (*y as i32);
            break;
        }
    }
    diff
}

unsafe fn f4(a0: *mut u8, a1: *const u8, a2: usize) -> *mut u8 {
    if a2 != 0 {
        ::std::ptr::copy(a1, a0, a2)
    }
    a0
}

unsafe fn f5(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchr(a0, a1)
}

unsafe fn f6(a0: *const libc::c_char, a1: i32) -> *const libc::c_char {
    (libc::strchr(a0, a1) as *const libc::c_char)
}

unsafe fn f7(a0: *const libc::c_char) -> usize {
    libc::strlen(a0)
}

unsafe fn f8(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::strcmp(a0, a1)
}

unsafe fn f9(a0: *const libc::c_char, a1: *const libc::c_char, a2: usize) -> i32 {
    libc::strncmp(a0, a1, a2)
}

unsafe fn f10(a0: *const u8, a1: i32, a2: usize) -> *mut ::libc::c_void {
    libc::memchr(a0 as *const ::libc::c_void, a1, a2)
}

unsafe fn f11(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strrchr(a0, a1)
}

unsafe fn f12(a0: *const u8, a1: i32, a2: usize) -> *const ::libc::c_void {
    libc::memchr(a0 as *const ::libc::c_void, a1, a2) as *const ::libc::c_void
}

unsafe fn f13(a0: *const libc::c_char, a1: i32) -> *const libc::c_char {
    (libc::strrchr(a0, a1) as *const libc::c_char)
}

unsafe fn f14(a0: *mut libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strrchr(a0, a1)
}

unsafe fn f15(a0: *const libc::c_char) -> *mut libc::c_char {
    c_strdup(a0)
}

unsafe fn f16(a0: *const libc::c_char, a1: *const libc::c_char) -> usize {
    libc::strcspn(a0, a1)
}

unsafe fn f17(a0: *const libc::c_char, a1: *const libc::c_char) -> usize {
    libc::strspn(a0, a1)
}

unsafe fn f18(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strstr(a0, a1)
}

unsafe fn f19(a0: *const libc::c_char, a1: *const libc::c_char) -> *const libc::c_char {
    (libc::strstr(a0, a1) as *const libc::c_char)
}

unsafe fn f20(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strstr(a0, a1)
}

unsafe fn f21(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strpbrk(a0, a1)
}

unsafe fn f22(a0: *const libc::c_char, a1: *const libc::c_char) -> *const libc::c_char {
    (libc::strpbrk(a0, a1) as *const libc::c_char)
}

unsafe fn f23(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strpbrk(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f24(a0: *const u8, a1: i32, a2: usize) -> *mut ::libc::c_void {
    libc::memrchr(a0 as *const ::libc::c_void, a1, a2)
}

#[cfg(target_os = "linux")]
unsafe fn f25(a0: *const u8, a1: i32, a2: usize) -> *const ::libc::c_void {
    libc::memrchr(a0 as *const ::libc::c_void, a1, a2) as *const ::libc::c_void
}

#[cfg(target_os = "linux")]
unsafe fn f26(a0: *mut u8, a1: i32, a2: usize) -> *mut ::libc::c_void {
    libc::memrchr(a0 as *const ::libc::c_void, a1, a2)
}

unsafe fn f27(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::strcasecmp(a0, a1)
}

// From the man page:
//
// The GNU-specific strerror_r() returns a pointer to a string containing the error message.  This
// may be either a pointer to a string that the function stores in buf, or a  pointer to some
// (immutable) static string (in which case buf is unused)
//
// So it's not 100% correct to always return a1. But the Rust libc version only returns int.
#[cfg(target_os = "linux")]
unsafe fn f28(a0: i32, a1: *mut libc::c_char, a2: usize) -> *mut libc::c_char {
    libc::strerror_r(a0, a1, a2);
    a1
}

#[cfg(target_os = "macos")]
unsafe fn f28(a0: i32, a1: *mut libc::c_char, a2: usize) -> i32 {
    libc::strerror_r(a0, a1, a2)
}

unsafe fn f29(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strcpy(a0, a1)
}

unsafe fn f30(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> *mut libc::c_char {
    libc::strncpy(a0, a1, a2)
}

unsafe fn f31(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strcat(a0, a1)
}

unsafe fn f32(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> *mut libc::c_char {
    libc::strncat(a0, a1, a2)
}

unsafe fn f33(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::strcoll(a0, a1)
}

unsafe fn f34(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> usize {
    libc::strxfrm(a0, a1, a2)
}

unsafe fn f35(a0: *const libc::c_char, a1: usize) -> usize {
    libc::strnlen(a0, a1)
}

unsafe fn f36(a0: *const libc::c_char, a1: *const libc::c_char, a2: usize) -> i32 {
    libc::strncasecmp(a0, a1, a2)
}

unsafe fn f37(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strtok(a0, a1)
}

unsafe fn f38(
    a0: *mut libc::c_char,
    a1: *const libc::c_char,
    a2: *mut *mut libc::c_char,
) -> *mut libc::c_char {
    libc::strtok_r(a0, a1, a2)
}

unsafe fn f39(a0: *mut *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libcc2rs::c_api::strsep(a0, a1)
}

unsafe fn f40(a0: i32) -> *mut libc::c_char {
    libc::strerror(a0)
}

unsafe fn f41(a0: i32) -> *mut libc::c_char {
    libc::strsignal(a0)
}

unsafe fn f42(a0: *const libc::c_char, a1: usize) -> *mut libc::c_char {
    libc::strndup(a0, a1)
}

unsafe fn f43(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::stpcpy(a0, a1)
}

unsafe fn f44(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> *mut libc::c_char {
    libcc2rs::c_api::stpncpy(a0, a1, a2)
}

unsafe fn f45(a0: *const ::libc::c_void, a1: *const ::libc::c_void, a2: usize) -> i32 {
    libc::memcmp(a0, a1, a2)
}

unsafe fn f46(a0: *mut ::libc::c_void, a1: usize) {
    libc::memset(a0, 0, a1);
}

unsafe fn f47(
    a0: *mut ::libc::c_void,
    a1: *const ::libc::c_void,
    a2: usize,
) -> *mut ::libc::c_void {
    libc::memcpy(a0, a1, a2).add(a2)
}

unsafe fn f48(
    a0: *mut ::libc::c_void,
    a1: *const ::libc::c_void,
    a2: i32,
    a3: usize,
) -> *mut ::libc::c_void {
    libc::memccpy(a0, a1, a2, a3)
}

unsafe fn f49(
    a0: *const ::libc::c_void,
    a1: usize,
    a2: *const ::libc::c_void,
    a3: usize,
) -> *mut ::libc::c_void {
    libc::memmem(a0, a1, a2, a3)
}

unsafe fn f50(a0: *const libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strcasestr(a0, a1)
}

unsafe fn f51(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchrnul(a0, a1)
}

unsafe fn f52(a0: *const libc::c_char, a1: *const libc::c_char) -> *const libc::c_char {
    libc::strcasestr(a0, a1).cast_const()
}

unsafe fn f53(a0: *mut libc::c_char, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::strcasestr(a0.cast_const(), a1)
}

unsafe fn f54(a0: *const libc::c_char, a1: i32) -> *const libc::c_char {
    libc::strchrnul(a0, a1).cast_const()
}

unsafe fn f55(a0: *mut libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchrnul(a0.cast_const(), a1)
}

unsafe fn f56(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> usize {
    libcc2rs::unsafe_cstring::strlcpy(a0, a1, a2)
}

unsafe fn f57(a0: *mut libc::c_char, a1: *const libc::c_char, a2: usize) -> usize {
    libcc2rs::unsafe_cstring::strlcat(a0, a1, a2)
}

unsafe fn f60(a0: *mut libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchr(a0, a1)
}

unsafe fn f61(a0: *mut u8, a1: i32, a2: usize) -> *mut ::libc::c_void {
    libc::memchr(a0 as *const ::libc::c_void, a1, a2)
}

#[cfg(target_os = "linux")]
unsafe fn f62(a0: *const u8, a1: i32) -> *const ::libc::c_void {
    libc::memchr(a0 as *const ::libc::c_void, a1, usize::MAX).cast_const()
}

#[cfg(target_os = "linux")]
unsafe fn f63(a0: *mut u8, a1: i32) -> *mut ::libc::c_void {
    libc::memchr(a0 as *const ::libc::c_void, a1, usize::MAX)
}

#[cfg(target_os = "linux")]
unsafe fn f64(a0: *const libc::c_char) -> *const libc::c_char {
    libcc2rs::unsafe_cstring::gnu_basename(a0).cast_const()
}

#[cfg(target_os = "linux")]
unsafe fn f65(a0: *mut libc::c_char) -> *mut libc::c_char {
    libcc2rs::unsafe_cstring::gnu_basename(a0)
}

unsafe fn f66(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchr(a0, a1)
}

unsafe fn f67(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strrchr(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f68(a0: *const libc::c_char) -> *mut libc::c_char {
    libcc2rs::unsafe_cstring::gnu_basename(a0)
}
