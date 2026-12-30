// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::Tag;

fn t1() -> Tag<()> {
    Tag::new()
}

fn t2<T1>() -> Tag<T1> {
    Tag::new()
}

fn f7<T1>(a0: &T1) -> &T1 {
    a0
}

fn f8() -> Tag<()> {
    Tag::new()
}

fn f9<T1>() -> Tag<T1> {
    Tag::new()
}

fn t3<const T1: usize>() -> Tag<()> {
    Tag::new()
}

fn f10<const T1: usize>() -> Tag<()> {
    Tag::new()
}

fn t4() -> Tag<()> {
    Tag::new()
}

fn f11() -> Tag<()> {
    Tag::new()
}
