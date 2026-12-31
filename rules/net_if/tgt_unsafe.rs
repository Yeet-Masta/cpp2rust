// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(a0: *const libc::c_char) -> u32 {
    libc::if_nametoindex(a0)
}

fn f2(a0: i32) -> u32 {
    libcc2rs::interface_at(a0)
}

unsafe fn f3(a0: *const libc::c_char, a1: i32) -> i32 {
    libcc2rs::c_wordexp_unsafe(a0, a1)
}

fn f4() -> *const libc::c_char {
    libcc2rs::c_next_word_unsafe()
}
