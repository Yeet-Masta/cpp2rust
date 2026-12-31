// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> libcc2rs::Pollfd {
    Default::default()
}

fn f1(a0: Ptr<Pollfd>, a1: u64, a2: i32) -> i32 {
    libcc2rs::c_poll(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f2(a0: Ptr<Pollfd>, a1: u64, a2: Ptr<Timespec>, a3: i32, a4: u64) -> i32 {
    libcc2rs::c_ppoll(a0, a1, a2, (a3 != 0).then_some(a4))
}
