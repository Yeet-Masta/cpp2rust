// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1(a0: i32) -> i32 {
    libcc2rs::feclearexcept(a0)
}

fn f2(a0: i32) -> i32 {
    libcc2rs::feraiseexcept(a0)
}

fn f3(a0: i32) -> i32 {
    libcc2rs::fetestexcept(a0)
}

fn f4() -> i32 {
    libcc2rs::fegetround()
}

fn f5(a0: i32) -> i32 {
    libcc2rs::fesetround(a0)
}
