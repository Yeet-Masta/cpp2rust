// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i8>, a1: Ptr<i8>) -> AnyPtr {
    libcc2rs::c_iconv_open(a0, a1)
}

fn f2(a0: AnyPtr, a1: Ptr<Ptr<i8>>, a2: Ptr<usize>, a3: Ptr<Ptr<i8>>, a4: Ptr<usize>) -> usize {
    libcc2rs::c_iconv(a0, a1, a2, a3, a4)
}

fn f3(a0: AnyPtr) -> i32 {
    libcc2rs::c_iconv_close(a0)
}
