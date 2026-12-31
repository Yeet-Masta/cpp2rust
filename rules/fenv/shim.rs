// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The floating-point environment of C. Rust assumes the default one, and so
// may evaluate constant expressions without raising exceptions or rounding as
// requested, like C without #pragma STDC FENV_ACCESS ON.
unsafe extern "C" {
    pub safe fn feclearexcept(exceptions: i32) -> i32;
    pub safe fn feraiseexcept(exceptions: i32) -> i32;
    pub safe fn fetestexcept(exceptions: i32) -> i32;
    pub safe fn fegetround() -> i32;
    pub safe fn fesetround(round: i32) -> i32;
}
