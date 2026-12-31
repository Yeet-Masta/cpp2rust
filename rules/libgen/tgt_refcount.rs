// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_basename(a0)
}

fn f2(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_dirname(a0)
}
