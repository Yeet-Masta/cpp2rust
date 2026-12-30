// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1(a0: i32) -> i32 {
    if (0..=255).contains(&a0) {
        (a0 as u8).to_ascii_uppercase() as i32
    } else {
        a0
    }
}

fn f2(a0: i32) -> i32 {
    libcc2rs::ctype::isalnum(a0)
}

fn f3(a0: i32) -> i32 {
    libcc2rs::ctype::isalpha(a0)
}

fn f4(a0: i32) -> i32 {
    libcc2rs::ctype::isblank(a0)
}

fn f5(a0: i32) -> i32 {
    libcc2rs::ctype::iscntrl(a0)
}

fn f6(a0: i32) -> i32 {
    libcc2rs::ctype::isdigit(a0)
}

fn f7(a0: i32) -> i32 {
    libcc2rs::ctype::isgraph(a0)
}

fn f8(a0: i32) -> i32 {
    libcc2rs::ctype::islower(a0)
}

fn f9(a0: i32) -> i32 {
    libcc2rs::ctype::isprint(a0)
}

fn f10(a0: i32) -> i32 {
    libcc2rs::ctype::ispunct(a0)
}

fn f11(a0: i32) -> i32 {
    libcc2rs::ctype::isspace(a0)
}

fn f12(a0: i32) -> i32 {
    libcc2rs::ctype::isupper(a0)
}

fn f13(a0: i32) -> i32 {
    libcc2rs::ctype::isxdigit(a0)
}

fn f14(a0: i32) -> i32 {
    libcc2rs::ctype::tolower(a0)
}

fn f15(a0: u32) -> i32 {
    libcc2rs::ctype::iswalnum(a0)
}

fn f16(a0: u32) -> i32 {
    libcc2rs::ctype::iswalpha(a0)
}

fn f17(a0: u32) -> i32 {
    libcc2rs::ctype::iswblank(a0)
}

fn f18(a0: u32) -> i32 {
    libcc2rs::ctype::iswcntrl(a0)
}

fn f19(a0: u32) -> i32 {
    libcc2rs::ctype::iswdigit(a0)
}

fn f20(a0: u32) -> i32 {
    libcc2rs::ctype::iswgraph(a0)
}

fn f21(a0: u32) -> i32 {
    libcc2rs::ctype::iswlower(a0)
}

fn f22(a0: u32) -> i32 {
    libcc2rs::ctype::iswprint(a0)
}

fn f23(a0: u32) -> i32 {
    libcc2rs::ctype::iswpunct(a0)
}

fn f24(a0: u32) -> i32 {
    libcc2rs::ctype::iswspace(a0)
}

fn f25(a0: u32) -> i32 {
    libcc2rs::ctype::iswupper(a0)
}

fn f26(a0: u32) -> i32 {
    libcc2rs::ctype::iswxdigit(a0)
}

fn f27(a0: u32) -> u32 {
    libcc2rs::ctype::towlower(a0)
}

fn f28(a0: u32) -> u32 {
    libcc2rs::ctype::towupper(a0)
}

fn f29(a0: i32) -> i32 {
    (a0 & !0x7f == 0) as i32
}

fn f30(a0: i32) -> i32 {
    a0 & 0x7f
}
