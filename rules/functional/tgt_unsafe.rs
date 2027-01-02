// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> *mut T1 {
    Default::default()
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn f1<T1>(a0: LvalueRef<T1>) -> *mut T1 {
    a0.as_ptr()
}

fn f2<T1>(a0: *mut T1) -> *mut T1 {
    a0
}

fn f3<T1>(a0: *mut T1) -> *mut T1 {
    a0
}

fn t3() -> StringHash {
    StringHash
}

fn f4(a0: &StringHash, a1: &Vec<libc::c_char>) -> usize {
    StringHash::hash(a1)
}

fn f5<T1>(a0: LvalueRef<Const<T1>>) -> *mut T1 {
    a0.as_ptr() as *mut T1
}

fn f6<T1>(a0: *mut T1) -> *const T1 {
    a0.cast_const()
}

fn f7<T1>(a0: *mut T1) -> *const T1 {
    a0.cast_const()
}
