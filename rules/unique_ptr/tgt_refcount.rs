// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t2<T1>() -> Option<Value<Box<[T1]>>> {
    None
}

fn t3<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t4<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: CppArray<T2>, T2: DefaultConstructible + ZeroInitialization>(
    a0: usize,
) -> Option<Value<Box<[T2]>>> {
    Some(Rc::new(RefCell::new(
        (0..a0)
            .map(|_| <T2>::default_constructed())
            .collect::<Box<[_]>>(),
    )))
}

fn f2<T1>(a0: &UniquePtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f3<T1>(a0: Ptr<T1>) -> UniquePtr<T1> {
    UniquePtr::new(a0)
}

fn f4<T1: ByteRepr>(a0: Ptr<T1>) -> Option<Value<Box<[T1]>>> {
    a0.to_owned_opt()
}

fn f5<T1: Destructible>(a0: &mut UniquePtr<T1>, a1: Ptr<T1>) {
    UniquePtr::reset(a0, a1)
}

fn f6<T1: Destructible>(a0: &mut Option<Value<Box<[T1]>>>, a1: Ptr<T1>) {
    reset_array(a0, a1.to_owned_opt())
}

fn f7<T1: ByteRepr>(a0: &Option<Value<Box<[T1]>>>) -> Ptr<T1> {
    a0.decay()
}

fn f8<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization, T2>(
    a0: T2,
) -> UniquePtr<T1> {
    UniquePtr::<T1>::make(a0)
}

fn f9<T1: Destructible>(a0: &mut Option<Value<Box<[T1]>>>) {
    reset_array(a0, None)
}

fn f11<T1>() -> Option<Value<Box<[T1]>>> {
    None
}

fn f13<T1>(a0: &mut Option<Value<Box<[T1]>>>) -> Option<Value<Box<[T1]>>> {
    a0.take()
}

fn f14<'a, T1: Destructible>(
    a0: &'a mut UniquePtr<T1>,
    a1: &mut UniquePtr<T1>,
) -> &'a mut UniquePtr<T1> {
    let __p = a1.release();
    UniquePtr::reset(&mut *a0, __p);
    a0
}

fn f15<'a, T1: Destructible>(
    a0: &'a mut Option<Value<Box<[T1]>>>,
    a1: &mut Option<Value<Box<[T1]>>>,
) -> &'a mut Option<Value<Box<[T1]>>> {
    let __p = a1.take();
    reset_array(&mut *a0, __p);
    a0
}

fn f16<T1: Destructible>(a0: &mut UniquePtr<T1>) {
    UniquePtr::reset(a0, Ptr::null())
}

fn f17<T1>(a0: &UniquePtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f18<T1>(a0: &UniquePtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f19<T1: ByteRepr>(a0: &Option<Value<Box<[T1]>>>, a1: usize) -> Ptr<T1> {
    a0.decay().offset(a1)
}

fn f22<T1, T2: Upcast<T1>>(a0: &mut UniquePtr<T2>) -> UniquePtr<T1> {
    a0.take_as::<T1>()
}

fn f23<'a, T1: Destructible, T2: Upcast<T1>>(
    a0: &'a mut UniquePtr<T1>,
    a1: &mut UniquePtr<T2>,
) -> &'a mut UniquePtr<T1> {
    let __p = <T2 as Upcast<T1>>::upcast(a1.release());
    UniquePtr::reset(&mut *a0, __p);
    a0
}

fn f24<T1>(a0: &mut UniquePtr<T1>) -> Ptr<T1> {
    a0.release()
}

fn f25<T1: Destructible>(a0: &mut UniquePtr<T1>) -> &mut UniquePtr<T1> {
    UniquePtr::reset(&mut *a0, Ptr::null());
    a0
}

fn f29<T1: Upcast<T2>, T2: ByteRepr>(a0: &UniquePtr<T1>, a1: &UniquePtr<T2>) -> bool {
    <T1 as Upcast<T2>>::upcast(a0.get()) == a1.get()
}
