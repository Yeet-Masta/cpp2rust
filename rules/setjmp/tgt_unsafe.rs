// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1(a0: u64, a1: u64, a2: i32) -> ! {
    libcc2rs::long_jump(a0, a1, a2)
}
