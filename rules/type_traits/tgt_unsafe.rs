// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1<T1>() -> T1 {
    unimplemented!()
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t4() -> TrueType {
    TrueType
}

fn t5() -> FalseType {
    FalseType
}

fn t6<const T1: usize>() -> Tag<()> {
    Tag::new()
}

fn t7<const T1: i32>() -> Tag<()> {
    Tag::new()
}
