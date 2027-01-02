// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Iterators that construct objects in raw storage.
#include <algorithm>
#include <cstdio>
#include <memory>
#include <scoped_allocator>
#include <string>
struct NoCopy {
  NoCopy() {}
  NoCopy(const NoCopy &) { throw 1; }
};
struct X {
  X(NoCopy &&) {}
};
template <class T> struct Hint {
  typedef T value_type;
  T *allocate(size_t n) {
    puts("plain");
    return std::allocator<T>().allocate(n);
  }
  T *allocate(size_t n, const void *) {
    puts("hint");
    return std::allocator<T>().allocate(n);
  }
  void deallocate(T *p, size_t n) { std::allocator<T>().deallocate(p, n); }
};
int main() {
  std::string a[3] = {"one", "two", "three"};
  std::allocator<std::string> alloc;
  std::string *p = alloc.allocate(3);
  auto end = std::copy(
      a, a + 3, std::raw_storage_iterator<std::string *, std::string>(p));
  printf("%s %s %d\n", p[0].c_str(), p[2].c_str(), end.base() == p + 3);
  std::destroy_n(p, 3);
  alloc.deallocate(p, 3);
  Hint<int> h;
  int *i = std::allocator_traits<Hint<int>>::allocate(h, 2, nullptr);
  h.deallocate(i, 2);
  using pair = std::pair<X, int>;
  std::scoped_allocator_adaptor<std::allocator<pair>> s;
  auto q = s.allocate(1);
  s.construct(q, std::piecewise_construct, std::tuple<NoCopy>{},
              std::make_tuple(7));
  printf("%d\n", q->second);
  s.deallocate(q, 1);
}
