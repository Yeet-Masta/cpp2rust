// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The algorithms for raw memory of <memory>.

#include <cstdio>
#include <memory>
#include <new>
#include <string>
struct T {
  std::string s;
  T(const char *c = "d") : s(c) {}
  ~T() { std::printf("~%s ", s.c_str()); }
};
int main() {
  alignas(T) unsigned char raw[4 * sizeof(T)];
  T *t = reinterpret_cast<T *>(raw);
  std::construct_at(t, "a");
  std::construct_at(t + 1, "b");
  std::destroy_at(t);
  std::destroy_at(t + 1);
  std::puts("");
  T src[3] = {"x", "y", "z"};
  std::uninitialized_copy(src, src + 3, t);
  std::destroy(t, t + 3);
  std::puts("");
  std::uninitialized_fill_n(t, 2, T("f"));
  std::destroy_n(t, 2);
  std::puts("");
  std::uninitialized_move_n(src, 2, t);
  std::destroy_n(t, 2);
  std::puts("");
  std::uninitialized_default_construct_n(t, 2);
  std::destroy_n(t, 2);
  std::puts("");
  int ib[4];
  std::uninitialized_value_construct(ib, ib + 4);
  std::printf("%d\n", ib[3]);
  std::uninitialized_copy_n("abc", 3, ib);
  std::printf("%d\n", ib[2]);
  auto *s = static_cast<std::string *>(::operator new(sizeof(std::string)));
  std::construct_at(s, 3, 'q');
  std::printf("%s\n", s->c_str());
  std::destroy_at(s);
  ::operator delete(s);
  return 0;
}
