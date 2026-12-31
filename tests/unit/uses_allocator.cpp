// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <memory>
#include <new>
#include <string>
#include <tuple>
#include <utility>
#include <vector>
struct T {
  using allocator_type = std::allocator<int>;
  int k;
  T(std::allocator_arg_t, const std::allocator<int> &, int x) : k(x) {}
};
void more();
int main() {
  more();
  std::allocator<int> a;
  T t(std::allocator_arg, a, 3);
  std::cout << t.k << '\n';
  std::tuple<int, std::string> q(std::allocator_arg, a, 1, "x");
  std::cout << std::get<1>(q) << '\n';
  std::map<int, std::string> m;
  m.emplace(std::piecewise_construct, std::forward_as_tuple(1),
            std::forward_as_tuple(3, 'z'));
  std::cout << m[1] << '\n';
  int *p = new (std::nothrow) int(4);
  std::cout << *p << '\n';
  delete p;
  void *v = ::operator new(16, std::nothrow);
  std::cout << (v != nullptr) << '\n';
  ::operator delete(v);
  auto u = std::make_obj_using_allocator<T>(a, 9);
  std::cout << u.k << '\n';
  auto w = std::make_obj_using_allocator<std::pair<int, T>>(a, 5, 6);
  std::cout << w.first << w.second.k << '\n';
  std::vector<int> z = std::make_obj_using_allocator<std::vector<int>>(a, 3, 4);
  std::cout << z.size() << z[2] << '\n';
  union S {
    char b[sizeof(T)];
    S() {}
  };
  alignas(T) S s;
  T *r = std::uninitialized_construct_using_allocator(
      reinterpret_cast<T *>(s.b), a, 8);
  std::cout << r->k << '\n';
}
#include <memory_resource>
void more() {
  std::pmr::monotonic_buffer_resource r;
  std::pmr::polymorphic_allocator<char> a(&r);
  std::tuple<int, std::pmr::string, std::tuple<std::pmr::string>> t(
      std::allocator_arg, a, 1, "two", std::make_tuple("three"));
  std::cout << std::get<1>(t) << (std::get<1>(t).get_allocator() == a)
            << (std::get<0>(std::get<2>(t)).get_allocator() == a) << '\n';
  std::tuple<int, std::pmr::string, std::tuple<std::pmr::string>> u(
      std::allocator_arg, a, std::move(t)),
      v(std::allocator_arg, a);
  std::cout << std::get<1>(u) << std::get<0>(v) << std::get<1>(v).size()
            << '\n';
  std::pmr::vector<std::tuple<int, std::pmr::string>> w(&r);
  w.emplace_back(1, "x");
  std::cout << (std::get<1>(w[0]).get_allocator() == a) << '\n';
}
