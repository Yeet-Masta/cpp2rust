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

fn t1() -> TableEntry {
    <TableEntry>::zero_init()
}

fn f4(a0: AnyPtr, a1: Ptr<AnyPtr>, a2: FnPtr<fn(AnyPtr, AnyPtr) -> i32>) -> AnyPtr {
    let __compare = a2;
    libcc2rs::c_tsearch(a0, a1, |__a, __b| __compare.call(__a, __b))
}

fn f5(a0: AnyPtr, a1: Ptr<AnyPtr>, a2: FnPtr<fn(AnyPtr, AnyPtr) -> i32>) -> AnyPtr {
    let __compare = a2;
    libcc2rs::c_tfind(a0, a1, |__a, __b| __compare.call(__a, __b))
}

fn f6(a0: AnyPtr, a1: Ptr<AnyPtr>, a2: FnPtr<fn(AnyPtr, AnyPtr) -> i32>) -> AnyPtr {
    let __compare = a2;
    libcc2rs::c_tdelete(a0, a1, |__a, __b| __compare.call(__a, __b))
}

fn f7(a0: AnyPtr, a1: FnPtr<fn(AnyPtr, u32, i32)>) {
    let __action = a1;
    libcc2rs::c_twalk(a0, |__node, __visit, __depth| {
        __action.call(__node, __visit, __depth)
    })
}

fn f8(a0: AnyPtr, a1: FnPtr<fn(AnyPtr)>) {
    let __free = a1;
    libcc2rs::c_tdestroy(a0, |__key| __free.call(__key))
}

fn f9(a0: usize) -> i32 {
    libcc2rs::c_hcreate(a0)
}

fn f10() {
    libcc2rs::c_hdestroy()
}

fn f11(a0: TableEntry, a1: u32) -> Ptr<TableEntry> {
    libcc2rs::c_hsearch(a0, a1)
}

fn f12(a0: AnyPtr, a1: AnyPtr) {
    libcc2rs::c_insque(a0, a1)
}

fn f13(a0: AnyPtr) {
    libcc2rs::c_remque(a0)
}

fn f14(a0: AnyPtr, a1: FnPtr<fn(AnyPtr, u32, AnyPtr)>, a2: AnyPtr) {
    let __action = a1;
    let __closure = a2;
    libcc2rs::c_twalk(a0, |__node, __visit, __depth| {
        __action.call(__node, __visit, __closure.clone())
    })
}
