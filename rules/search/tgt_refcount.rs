// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: AnyPtr, a1: usize, a2: usize, a3: FnPtr<fn(AnyPtr, AnyPtr, AnyPtr) -> i32>, a4: AnyPtr) {
    let __arg = a4;
    let __compare = a3;
    libcc2rs::c_sort(a0, a1, a2, |__a, __b| {
        __compare.call(__a, __b, __arg.clone())
    })
}

fn f2(
    a0: AnyPtr,
    a1: AnyPtr,
    a2: Ptr<usize>,
    a3: usize,
    a4: FnPtr<fn(AnyPtr, AnyPtr) -> i32>,
) -> AnyPtr {
    let __compare = a4;
    libcc2rs::c_lfind(a0, a1, a2.read(), a3, |__a, __b| __compare.call(__a, __b))
}

fn f3(
    a0: AnyPtr,
    a1: AnyPtr,
    a2: Ptr<usize>,
    a3: usize,
    a4: FnPtr<fn(AnyPtr, AnyPtr) -> i32>,
) -> AnyPtr {
    let __compare = a4;
    libcc2rs::c_lsearch(a0, a1, a2, a3, |__a, __b| __compare.call(__a, __b))
}
