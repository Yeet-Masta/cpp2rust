// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to enums of the standard library.
#include <cstdio>
#include <memory>
#include <new>
#include <system_error>
static std::errc e = std::errc::invalid_argument;
std::align_val_t a{16};
struct T {
  static inline std::errc f = std::errc::bad_address;
  std::errc g = std::errc::bad_address;
};
int main() {
  static std::errc l = std::errc::io_error;
  std::errc *p = &l;
  T t;
  *p = t.g;
  printf("%d %d %d %d\n", int(e), int(a), int(l), int(T::f));
}
