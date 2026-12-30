// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <memory>
#include <new>
#include <string>
#include <vector>
template <class T> struct Slot {
  alignas(T) unsigned char raw[sizeof(T)];
  T *p = nullptr;
  template <class... A> void make(A &&...a) {
    p = ::new (static_cast<void *>(raw)) T(std::forward<A>(a)...);
  }
};
template <class T, class A = std::allocator<T>> struct Vec {
  typedef std::allocator_traits<A> Tr;
  A a;
  T *d = nullptr;
  std::size_t n = 0, c = 0;
  void push(const T &v) {
    if (n == c) {
      std::size_t k = c ? 2 * c : 1;
      T *q = Tr::allocate(a, k);
      for (std::size_t i = 0; i < n; i++) {
        Tr::construct(a, q + i, std::move(d[i]));
        Tr::destroy(a, d + i);
      }
      if (d)
        Tr::deallocate(a, d, c);
      d = q;
      c = k;
    }
    Tr::construct(a, d + n, v);
    ++n;
  }
  ~Vec() {
    for (std::size_t i = 0; i < n; i++)
      Tr::destroy(a, d + i);
    if (d)
      Tr::deallocate(a, d, c);
  }
};
struct Noisy {
  int v;
  Noisy(int v) : v(v) {}
  Noisy(const Noisy &o) : v(o.v) { printf("copy%d ", v); }
  Noisy(Noisy &&o) : v(o.v) { o.v = 0; }
  ~Noisy() { printf("~%d ", v); }
};
int main() {
  std::string *s = std::allocator<std::string>().allocate(1);
  ::new (s) std::string("abc");
  printf("%s\n", s->c_str());
  s->~basic_string();
  std::allocator<std::string>().deallocate(s, 1);
  Vec<Noisy> v;
  for (int i = 1; i < 4; i++)
    v.push(Noisy(i));
  printf("\n%d\n", (int)v.c);
  Vec<std::string> w;
  w.push("x");
  w.push("y");
  w.push("z");
  printf("%s\n", w.d[2].c_str());
}
