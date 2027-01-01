// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdint>
#include <cstdio>
#include <cstring>
static void copy(char *dst, const void *src, size_t n) {
  std::memmove(dst, src, n);
}
static void from_int(uint64_t base, std::ptrdiff_t delta, char *to) {
  copy(to, reinterpret_cast<const void *>(base + delta), 3);
}
static const void *pick(bool b, uint64_t p) {
  return b ? (const void *)p : (void *)0;
}
static void put(size_t op, const void *q) { std::memcpy((void *)op, q, 2); }
int main() {
  char a[8] = "abcdefg";
  char b[8] = {};
  from_int(reinterpret_cast<uint64_t>(a), 2, b);
  std::puts(b);
  std::puts(static_cast<const char *>(pick(true, (uint64_t)a)));
  std::printf("%d\n", pick(false, 1) == nullptr);
  put((size_t)(b + 1), a);
  std::puts(b);
}
