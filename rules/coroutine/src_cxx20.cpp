// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <coroutine>

void *f1(void *a0) { return std::__cpp2rust_coroutine_from_promise(a0); }

void *f2(void *a0) { return std::__cpp2rust_coroutine_promise(a0); }

bool f3(void *a0) { return std::__cpp2rust_coroutine_done(a0); }

void f4(void *a0) { return std::__cpp2rust_coroutine_resume(a0); }

void f5(void *a0) { return std::__cpp2rust_coroutine_destroy(a0); }

void *f6() { return std::__cpp2rust_noop_coroutine(); }
