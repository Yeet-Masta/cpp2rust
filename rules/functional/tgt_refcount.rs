// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn f1<T1: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    a0.as_pointer()
}

fn f2<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f3<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn t3() -> StringHash {
    StringHash
}

fn f4(a0: &StringHash, a1: &Vec<i8>) -> usize {
    StringHash::hash(a1)
}

fn f5<T1: ByteRepr>(a0: LvalueRef<Const<T1>>) -> Ptr<T1> {
    a0.const_cast()
}

fn f6<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f7<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}
