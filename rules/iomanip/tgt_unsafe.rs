// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> SetWidth {
    SetWidth(0)
}

fn t2() -> SetPrecision {
    SetPrecision(0)
}

fn t3() -> SetFill {
    SetFill(b' ' as i8)
}

fn f1(a0: i32) -> SetWidth {
    SetWidth(a0)
}

fn f2(a0: i32) -> SetPrecision {
    SetPrecision(a0)
}

fn f3(a0: libc::c_char) -> SetFill {
    SetFill(a0 as i8)
}

fn f4(a0: &mut Stream, a1: SetWidth) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f5(a0: &mut Stream, a1: SetPrecision) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f6(a0: &mut Stream, a1: SetFill) -> &mut Stream {
    a0.put(a1);
    a0
}

fn f7(a0: &mut Stream, a1: SetWidth) -> &mut Stream {
    a0.extract(&mut { a1 });
    a0
}
