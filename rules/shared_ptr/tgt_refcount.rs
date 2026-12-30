// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;

fn f3<T1, T2: Upcast<T1> + Destructible + 'static>(a0: Ptr<T2>) -> SharedPtr<T1> {
    SharedPtr::<T2>::new(a0).cast::<T1>()
}

fn f6<T1, T2: Upcast<T1>>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.clone().cast::<T1>()
}

fn f7<T1, T2: Upcast<T1>>(a0: &mut SharedPtr<T2>) -> SharedPtr<T1> {
    a0.take_as::<T1>()
}

fn f8<T1, T2: Upcast<T1> + Destructible + 'static>(a0: &mut UniquePtr<T2>) -> SharedPtr<T1> {
    SharedPtr::<T2>::new(a0.release()).cast::<T1>()
}

fn f9<T1, T2>(a0: &SharedPtr<T2>, a1: Ptr<T1>) -> SharedPtr<T1> {
    a0.alias(a1)
}

fn f11<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization + 'static, T2>(
    a0: T2,
) -> SharedPtr<T1> {
    SharedPtr::<T1>::make(a0)
}

fn f12<'a, T1>(a0: &'a mut SharedPtr<T1>, a1: &SharedPtr<T1>) -> &'a mut SharedPtr<T1> {
    let __p = a1.clone();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

fn f13<'a, T1>(a0: &'a mut SharedPtr<T1>, a1: &mut SharedPtr<T1>) -> &'a mut SharedPtr<T1> {
    let __p = std::mem::take(a1);
    SharedPtr::assign(&mut *a0, __p);
    a0
}

fn f14<'a, T1, T2: Upcast<T1>>(
    a0: &'a mut SharedPtr<T1>,
    a1: &SharedPtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = a1.clone().cast::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

fn f15<'a, T1, T2: Upcast<T1>>(
    a0: &'a mut SharedPtr<T1>,
    a1: &mut SharedPtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = a1.take_as::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

fn f16<'a, T1, T2: Upcast<T1> + Destructible + 'static>(
    a0: &'a mut SharedPtr<T1>,
    a1: &mut UniquePtr<T2>,
) -> &'a mut SharedPtr<T1> {
    let __p = SharedPtr::<T2>::new(a1.release()).cast::<T1>();
    SharedPtr::assign(&mut *a0, __p);
    a0
}

fn f17<T1>(a0: &mut SharedPtr<T1>) {
    SharedPtr::assign(a0, SharedPtr::default())
}

fn f18<T1, T2: Upcast<T1> + Destructible + 'static>(a0: &mut SharedPtr<T1>, a1: Ptr<T2>) {
    SharedPtr::assign(a0, SharedPtr::<T2>::new(a1).cast::<T1>())
}

fn f19<T1>(a0: &SharedPtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f20<T1>(a0: &SharedPtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f21<T1>(a0: &SharedPtr<T1>) -> Ptr<T1> {
    a0.get()
}

fn f24<T1: Upcast<T2>, T2: ByteRepr>(a0: &SharedPtr<T1>, a1: &SharedPtr<T2>) -> bool {
    <T1 as Upcast<T2>>::upcast(a0.get()) == a1.get()
}

fn f29<T1, T2: Downcast<T1>>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.alias(<T2 as Downcast<T1>>::downcast(a0.get()))
}

fn f30<T1: 'static, T2: Polymorphic>(a0: &SharedPtr<T2>) -> SharedPtr<T1> {
    a0.dynamic_cast::<T1>()
}

fn f41<T1, T2: Upcast<T1>>(a0: &SharedPtr<T2>) -> WeakPtr<T1> {
    a0.clone().cast::<T1>().downgrade()
}

fn f44<'a, T1, T2: Upcast<T1>>(a0: &'a mut WeakPtr<T1>, a1: &SharedPtr<T2>) -> &'a mut WeakPtr<T1> {
    *a0 = a1.clone().cast::<T1>().downgrade();
    a0
}
