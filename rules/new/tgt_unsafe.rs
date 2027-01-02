// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> usize {
    0
}

fn t2() -> u8 {
    0
}

fn t3() -> u8 {
    0
}

unsafe fn f1(a0: usize) -> *mut ::libc::c_void {
    c_malloc(a0)
}

unsafe fn f2(a0: *mut ::libc::c_void) {
    c_free(a0)
}

unsafe fn f3(a0: usize) -> *mut ::libc::c_void {
    c_malloc(a0)
}

unsafe fn f4(a0: *mut ::libc::c_void) {
    c_free(a0)
}

fn f5<T1>(a0: *mut T1) -> *mut T1 {
    a0
}

unsafe fn f6(a0: usize, a1: usize) -> *mut ::libc::c_void {
    c_aligned_malloc(a0, a1)
}

unsafe fn f7(a0: *mut ::libc::c_void, a1: usize) {
    c_free(a0)
}

unsafe fn f8(a0: usize, a1: usize) -> *mut ::libc::c_void {
    c_aligned_malloc(a0, a1)
}

unsafe fn f9(a0: *mut ::libc::c_void, a1: usize) {
    c_free(a0)
}

unsafe fn f10(a0: *mut ::libc::c_void, a1: usize) {
    c_free(a0)
}

unsafe fn f11(a0: *mut ::libc::c_void, a1: usize) {
    c_free(a0)
}

fn f12() -> *const u8 {
    &0
}

unsafe fn f13(a0: usize, a1: &u8) -> *mut ::libc::c_void {
    c_malloc(a0)
}

unsafe fn f14(a0: usize, a1: &u8) -> *mut ::libc::c_void {
    c_malloc(a0)
}

fn f15() -> u8 {
    0
}

fn f16(a0: *mut ::libc::c_void, a1: *mut ::libc::c_void) {
    let _: (*mut ::libc::c_void, *mut ::libc::c_void) = (a0, a1);
}

fn f17(a0: *mut ::libc::c_void, a1: *mut ::libc::c_void) {
    let _: (*mut ::libc::c_void, *mut ::libc::c_void) = (a0, a1);
}

unsafe fn f18(a0: *mut ::libc::c_void, a1: usize, a2: usize) {
    c_free(a0)
}

unsafe fn f19(a0: *mut ::libc::c_void, a1: usize, a2: usize) {
    c_free(a0)
}

unsafe fn f20(a0: usize, a1: usize, a2: &u8) -> *mut ::libc::c_void {
    c_aligned_malloc(a0, a1)
}

unsafe fn f21(a0: usize, a1: usize, a2: &u8) -> *mut ::libc::c_void {
    c_aligned_malloc(a0, a1)
}

unsafe fn f22(a0: *mut ::libc::c_void, a1: &u8) {
    c_free(a0)
}

unsafe fn f23(a0: *mut ::libc::c_void, a1: &u8) {
    c_free(a0)
}

unsafe fn f24(a0: *mut ::libc::c_void, a1: usize, a2: &u8) {
    c_free(a0)
}

unsafe fn f25(a0: *mut ::libc::c_void, a1: usize, a2: &u8) {
    c_free(a0)
}
