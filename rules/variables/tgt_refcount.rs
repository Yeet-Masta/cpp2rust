// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1() -> Ptr<In6Addr> {
    libcc2rs::c_in6addr(false)
}

fn f2() -> Ptr<In6Addr> {
    libcc2rs::c_in6addr(true)
}

fn f3() -> Ptr<i32> {
    libcc2rs::c_daylight()
}

fn f4() -> Ptr<i64> {
    libcc2rs::c_timezone()
}

fn f5() -> Ptr<Box<[Ptr<i8>]>> {
    libcc2rs::c_tzname()
}

fn f6() -> Ptr<i32> {
    libcc2rs::c_signgam()
}

#[cfg(target_os = "linux")]
fn f7() -> Ptr<Ptr<i8>> {
    libcc2rs::c_program_name(false)
}

#[cfg(target_os = "linux")]
fn f8() -> Ptr<Ptr<i8>> {
    libcc2rs::c_program_name(true)
}

#[cfg(target_os = "linux")]
fn f9() -> Ptr<i8> {
    libcc2rs::c_single_threaded()
}
