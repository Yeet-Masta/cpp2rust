// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <cstdio>
#include <type_traits>
struct S {
  int v;
  S(std::nullptr_t) : v(1) {}
  S(int *) : v(2) {}
};
int f(std::nullptr_t) { return 1; }
int f(int *p) { return p ? 3 : 2; }
int impl(std::true_type) { return 1; }
int impl(std::false_type) { return 0; }
template <class T> int g(T) {
  return impl(std::is_integral<T>()) * 10 + impl(std::is_pointer<T>{});
}
template <class T> bool is_null(T p) { return p == nullptr; }
int main() {
  std::nullptr_t n = nullptr;
  auto m = nullptr;
  int *p = n;
  const char *c = m;
  int x = 0;
  printf("%d %d %d %d\n", f(nullptr), f(p), f(&x), f(n));
  printf("%d %d %d\n", p == n, c == nullptr, n == m);
  printf("%d %d\n", S(nullptr).v, S(p).v);
  printf("%d %d %d\n", g(1), g(1.5), g(&x));
  printf("%d %d\n", is_null(p), is_null(nullptr));
  std::integral_constant<int, 5> five;
  std::bool_constant<true> t;
  std::true_type u = t;
  printf("%d %d %d %d\n", five(), five.value, t(), static_cast<bool>(u));
  printf("%d\n", sizeof(std::nullptr_t) == sizeof(void *));
}
