// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include_next <assert.h>

#undef assert

#ifdef __cplusplus
#ifndef CPP2RUST_ASSERT_FAIL_DEFINED
#define CPP2RUST_ASSERT_FAIL_DEFINED
constexpr bool cpp2rust_assert_fail(bool condition) {
  if (!condition) {
    __builtin_trap();
  }
  return false;
}
#endif // CPP2RUST_ASSERT_FAIL_DEFINED
#else
#include <stdbool.h>
bool cpp2rust_assert_fail(bool condition) __attribute__((noreturn));
#endif // __cplusplus

// The file may be included again, after another definition of NDEBUG.
#ifdef NDEBUG
#define assert(...) ((void)0)
#elif defined(__cplusplus)
#define assert(...) cpp2rust_assert_fail(static_cast<bool>(__VA_ARGS__))
#else
#define assert(...) cpp2rust_assert_fail(__VA_ARGS__)
#endif
