// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::allocator that C++20 removed.
#include <cstdio>
#include <memory>
#include <vector>
template <typename T> struct MyAlloc : std::allocator<T> {
  template <typename U> struct rebind {
    typedef MyAlloc<U> other;
  };
  MyAlloc() = default;
  MyAlloc(const MyAlloc &) = default;
  template <typename U> MyAlloc(const MyAlloc<U> &) {}
  void construct(T *p) { ::new ((void *)p) T(); }
  void destroy(T *p) { p->~T(); }
};
int main() {
  MyAlloc<int> a;
  auto p = std::allocate_shared<int>(a);
  int *q = a.allocate(3);
  q[0] = 4;
  printf("%d %d\n", *p, q[0]);
  a.deallocate(q, 3);
  int *r = a.allocate(3, nullptr);
  a.deallocate(r, 3);
  std::allocator<int> s;
  int *t = s.allocate(3, r);
  s.deallocate(t, 3);
  using Tr = std::allocator_traits<std::allocator<int>>;
  t = Tr::allocate(s, 3, r);
  printf("%d\n", t != nullptr && Tr::max_size(s) > 1000 && s.max_size() > 1000);
  Tr::deallocate(s, t, 3);
}
