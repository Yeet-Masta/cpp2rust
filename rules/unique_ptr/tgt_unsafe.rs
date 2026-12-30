// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1<T1>() -> UniquePtr<T1> {
    UniquePtr::default()
}

fn t2<T1>() -> Option<Box<[T1]>> {
    None
}

fn t3<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t4<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn f1<T1: CppArray<T2>, T2: DefaultConstructible>(a0: usize) -> Option<Box<[T2]>> {
    Some(
        (0..a0)
            .map(|_| <T2>::default_constructed())
            .collect::<Box<[_]>>(),
    )
}

fn f2<T1>(a0: &UniquePtr<T1>) -> *mut T1 {
    a0.get()
}

fn f3<T1>(a0: *mut T1) -> UniquePtr<T1> {
    UniquePtr::new(a0)
}

unsafe fn f4<T1>(a0: *mut T1) -> Option<Box<[T1]>> {
    owned_array(a0)
}

unsafe fn f5<T1: Destructible>(a0: &mut UniquePtr<T1>, a1: *mut T1) {
    UniquePtr::reset(a0, a1)
}

unsafe fn f6<T1: Destructible>(a0: &mut Option<Box<[T1]>>, a1: *mut T1) {
    reset_array(a0, owned_array(a1))
}

fn f7<T1>(a0: &mut Option<Box<[T1]>>) -> *mut T1 {
    a0.as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
}

unsafe fn f8<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization, T2>(
    a0: T2,
) -> UniquePtr<T1> {
    UniquePtr::<T1>::make(a0)
}

unsafe fn f9<T1: Destructible>(a0: &mut Option<Box<[T1]>>) {
    reset_array(a0, None)
}

fn f10<T1>() -> UniquePtr<T1> {
    UniquePtr::default()
}

fn f11<T1>() -> Option<Box<[T1]>> {
    None
}

fn f12<T1>(a0: &mut UniquePtr<T1>) -> UniquePtr<T1> {
    a0.take()
}

fn f13<T1>(a0: &mut Option<Box<[T1]>>) -> Option<Box<[T1]>> {
    a0.take()
}

unsafe fn f14<'a, T1: Destructible>(
    a0: &'a mut UniquePtr<T1>,
    a1: &mut UniquePtr<T1>,
) -> &'a mut UniquePtr<T1> {
    let __p = a1.release();
    UniquePtr::reset(&mut *a0, __p);
    a0
}

unsafe fn f15<'a, T1: Destructible>(
    a0: &'a mut Option<Box<[T1]>>,
    a1: &mut Option<Box<[T1]>>,
) -> &'a mut Option<Box<[T1]>> {
    let __p = a1.take();
    reset_array(&mut *a0, __p);
    a0
}

unsafe fn f16<T1: Destructible>(a0: &mut UniquePtr<T1>) {
    UniquePtr::reset(a0, ::std::ptr::null_mut())
}

fn f17<T1>(a0: &UniquePtr<T1>) -> *mut T1 {
    a0.get()
}

fn f18<T1>(a0: &UniquePtr<T1>) -> *mut T1 {
    a0.get()
}

unsafe fn f19<T1>(a0: &Option<Box<[T1]>>, a1: usize) -> *mut T1 {
    a0.as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut T1)
        .add(a1)
}

fn f20<T1>(a0: &UniquePtr<T1>) -> bool {
    a0.is_null()
}

fn f21<T1>(a0: &UniquePtr<T1>) -> bool {
    !a0.is_null()
}

unsafe fn f22<T1, T2: Upcast<T1>>(a0: &mut UniquePtr<T2>) -> UniquePtr<T1> {
    a0.take_as::<T1>()
}

unsafe fn f23<'a, T1: Destructible, T2: Upcast<T1>>(
    a0: &'a mut UniquePtr<T1>,
    a1: &mut UniquePtr<T2>,
) -> &'a mut UniquePtr<T1> {
    let __p = <T2 as Upcast<T1>>::upcast(a1.release());
    UniquePtr::reset(&mut *a0, __p);
    a0
}

fn f24<T1>(a0: &mut UniquePtr<T1>) -> *mut T1 {
    a0.release()
}

unsafe fn f25<T1: Destructible>(a0: &mut UniquePtr<T1>) -> &mut UniquePtr<T1> {
    UniquePtr::reset(&mut *a0, ::std::ptr::null_mut());
    a0
}

fn f26<T1>() -> UniquePtr<T1> {
    UniquePtr::default()
}

fn f27<T1>(a0: &UniquePtr<T1>) -> bool {
    !a0.is_null()
}

fn f28<T1>(a0: &mut UniquePtr<T1>, a1: &mut UniquePtr<T1>) {
    std::mem::swap(a0, a1)
}

unsafe fn f29<T1: Upcast<T2>, T2>(a0: &UniquePtr<T1>, a1: &UniquePtr<T2>) -> bool {
    <T1 as Upcast<T2>>::upcast(a0.get()) == a1.get()
}
