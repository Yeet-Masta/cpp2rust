// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

fn t1<T1>() -> SharedPtr<T1> {
    SharedPtr::default()
}

fn t2<T1>() -> WeakPtr<T1> {
    WeakPtr::default()
}

fn f1<T1>() -> SharedPtr<T1> {
    SharedPtr::default()
}

fn f2<T1>() -> SharedPtr<T1> {
    SharedPtr::default()
}

unsafe fn f3<T1, T2: Upcast<T1> + Destructible + 'static>(a0: *mut T2) -> SharedPtr<T1> {
    SharedPtr::<T2>::new(a0).cast::<T1>()
}

fn f4<T1>(a0: &SharedPtr<T1>) -> SharedPtr<T1> {
    a0.clone()
}

fn f5<T1>(a0: &mut SharedPtr<T1>) -> SharedPtr<T1> {
    std::mem::take(a0)
}

unsafe fn f6<T1, T2: Upcast<T1>>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.clone().cast::<T1>()
}

unsafe fn f7<T1, T2: Upcast<T1>>(a0: &mut SharedPtr<T2>) -> SharedPtr<T1> {
    a0.take_as::<T1>()
}

unsafe fn f8<T1, T2: Upcast<T1> + Destructible + 'static>(a0: &mut UniquePtr<T2>) -> SharedPtr<T1> {
    SharedPtr::<T2>::new(a0.release()).cast::<T1>()
}

fn f9<T1, T2>(a0: &SharedPtr<T2>, a1: *mut T1) -> SharedPtr<T1> {
    a0.alias(a1)
}

unsafe fn f11<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + 'static, T2>(
    a0: T2,
) -> SharedPtr<T1> {
    SharedPtr::<T1>::make(a0)
}

unsafe fn f12<'a, T1>(a0: &'a mut SharedPtr<T1>, a1: &SharedPtr<T1>) -> &'a mut SharedPtr<T1> {
    let __p = a1.clone();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

unsafe fn f13<'a, T1>(a0: &'a mut SharedPtr<T1>, a1: &mut SharedPtr<T1>) -> &'a mut SharedPtr<T1> {
    let __p = std::mem::take(a1);
    SharedPtr::assign(&mut *a0, __p);
    a0
}

unsafe fn f14<'a, T1, T2: Upcast<T1>>(
    a0: &'a mut SharedPtr<T1>,
    a1: &SharedPtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = a1.clone().cast::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

unsafe fn f15<'a, T1, T2: Upcast<T1>>(
    a0: &'a mut SharedPtr<T1>,
    a1: &mut SharedPtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = a1.take_as::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

unsafe fn f16<'a, T1, T2: Upcast<T1> + Destructible + 'static>(
    a0: &'a mut SharedPtr<T1>,
    a1: &mut UniquePtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = SharedPtr::<T2>::new(a1.release()).cast::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

unsafe fn f17<T1>(a0: &mut SharedPtr<T1>) {
    SharedPtr::assign(a0, SharedPtr::default())
}

unsafe fn f18<T1, T2: Upcast<T1> + Destructible + 'static>(a0: &mut SharedPtr<T1>, a1: *mut T2) {
    SharedPtr::assign(a0, SharedPtr::<T2>::new(a1).cast::<T1>())
}

fn f19<T1>(a0: &SharedPtr<T1>) -> *mut T1 {
    a0.get()
}

fn f20<T1>(a0: &SharedPtr<T1>) -> *mut T1 {
    a0.get()
}

fn f21<T1>(a0: &SharedPtr<T1>) -> *mut T1 {
    a0.get()
}

fn f22<T1>(a0: &SharedPtr<T1>) -> i64 {
    a0.use_count()
}

fn f23<T1>(a0: &SharedPtr<T1>) -> bool {
    !a0.is_null()
}

unsafe fn f24<T1: Upcast<T2>, T2>(a0: &SharedPtr<T1>, a1: &SharedPtr<T2>) -> bool {
    <T1 as Upcast<T2>>::upcast(a0.get()) == a1.get()
}

fn f25<T1>(a0: &SharedPtr<T1>) -> bool {
    a0.is_null()
}

fn f28<T1>(a0: &mut SharedPtr<T1>, a1: &mut SharedPtr<T1>) {
    std::mem::swap(a0, a1)
}

unsafe fn f29<T1, T2: Downcast<T1>>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.alias(<T2 as Downcast<T1>>::downcast(a0.get()))
}

unsafe fn f30<T1: 'static, T2: Polymorphic>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.dynamic_cast::<T1>()
}

fn f40<T1>() -> WeakPtr<T1> {
    WeakPtr::default()
}

unsafe fn f41<T1, T2: Upcast<T1>>(a0: &SharedPtr<T2>) -> WeakPtr<T1> {
    a0.clone().cast::<T1>().downgrade()
}

fn f42<T1>(a0: &WeakPtr<T1>) -> WeakPtr<T1> {
    a0.clone()
}

fn f43<T1>(a0: &mut WeakPtr<T1>) -> WeakPtr<T1> {
    std::mem::take(a0)
}

unsafe fn f44<'a, T1, T2: Upcast<T1>>(
    a0: &'a mut WeakPtr<T1>,
    a1: &SharedPtr<T2>,
) -> &'a mut WeakPtr<T1> {
    *a0 = a1.clone().cast::<T1>().downgrade();
    a0
}

fn f45<'a, T1>(a0: &'a mut WeakPtr<T1>, a1: &WeakPtr<T1>) -> &'a mut WeakPtr<T1> {
    *a0 = a1.clone();
    a0
}

fn f46<'a, T1>(a0: &'a mut WeakPtr<T1>, a1: &mut WeakPtr<T1>) -> &'a mut WeakPtr<T1> {
    *a0 = std::mem::take(a1);
    a0
}

fn f47<T1>(a0: &WeakPtr<T1>) -> SharedPtr<T1> {
    a0.lock()
}

fn f48<T1>(a0: &WeakPtr<T1>) -> bool {
    a0.use_count() == 0
}

fn f49<T1>(a0: &WeakPtr<T1>) -> i64 {
    a0.use_count()
}

fn f50<T1>(a0: &mut WeakPtr<T1>) {
    *a0 = WeakPtr::default()
}
