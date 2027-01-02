// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Node handles, numbers in hexadecimal, tuple-likes, and sentinels of streams.
// several library fixes
#include <array>
#include <charconv>
#include <cmath>
#include <deque>
#include <exception>
#include <functional>
#include <iostream>
#include <iterator>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <tuple>
#include <unordered_set>
#include <variant>
#include <vector>
struct X {
  int sum(int i) const { return i + n; }
  int n;
};
int main() {
  std::map<int, int> m{{1, 10}, {2, 20}};
  auto node = m.extract(1);
  std::cout << (node.get_allocator() == m.get_allocator())
            << (node.get_allocator() != m.get_allocator()) << '\n';
  node = std::move(node);
  std::cout << node.empty() << '\n';
  for (auto f : {std::chars_format::hex, std::chars_format::general,
                 std::chars_format::fixed}) {
    for (std::string s : {"inf", "-INFINITY", "nan", "1.5", "a.8"}) {
      double d = 3;
      auto r = std::from_chars(s.data(), s.data() + s.size(), d, f);
      std::cout << (r.ec == std::errc()) << r.ptr - s.data() << ' ' << d
                << '\n';
    }
  }
  std::exception_ptr p1 = std::make_exception_ptr(4), p2;
  p2 = std::move(p1);
  std::cout << (p1 == nullptr) << (p2 == nullptr) << '\n';
  p1 = p2;
  std::cout << (p1 == p2) << '\n';
  std::vector<int> v{1, 2, 3};
  std::vector<int>::iterator it = v.begin();
  std::vector<int>::const_iterator ci = v.begin();
  std::cout << (it != ci) << (ci != it) << (ci == it) << (it < ci) << (ci - it)
            << '\n';
  X x{4};
  std::variant<X, X *, std::reference_wrapper<X>> vobj{X{1}};
  std::cout << std::visit(&X::n, vobj);
  std::variant<int, short> varg{2};
  std::cout << std::visit(&X::sum, vobj, varg);
  vobj = &x;
  std::cout << std::visit(&X::n, vobj) << std::visit(&X::sum, vobj, varg);
  vobj = std::ref(x);
  x.n = 7;
  std::cout << std::visit(&X::n, vobj) << std::visit(&X::sum, vobj, varg)
            << '\n';
  std::istringstream in("3 4 5");
  int total = 0;
#if __cplusplus >= 202002L
  for (std::istream_iterator<int> i(in); i != std::default_sentinel; ++i)
    total += *i;
#endif
  std::cout << total << '\n';
#if __cpp_lib_tuple_like
  std::cout << (std::tuple(1, 2) == std::array{1, 2})
            << (std::tuple(1, 2) < std::array{1, 3})
            << (std::tuple(1, 2L) == std::pair(1, 2)) << '\n';
#endif
}
