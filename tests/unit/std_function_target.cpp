// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <functional>
#include <iostream>
#include <string>
#include <typeinfo>
int inc(int x) { return x + 1; }
struct Add {
  int n;
  int operator()(int x) const { return x + n; }
};
int main() {
  std::function<int(int)> g = inc, h = Add{5}, e;
  std::cout << (g.target_type() == typeid(int (*)(int)))
            << (h.target_type() == typeid(Add))
            << (e.target_type() == typeid(void))
            << (h.target_type() == g.target_type()) << '\n';
  std::cout << (*g.target<int (*)(int)>())(2)
            << (*g.target<int (*)(int)>() == inc)
            << (g.target<Add>() == nullptr) << h.target<Add>()->n << '\n';
  h.target<Add>()->n = 7;
  std::cout << h(1) << '\n';
  auto l = [](int x) { return x * 3; };
  g = l;
  std::cout << (g.target_type() == typeid(l))
            << (g.target<decltype(l)>() != nullptr) << '\n';
  std::function<int(int)> r = std::ref(h);
  h = inc;
  std::cout << r(1) << '\n';
  std::function<int(const Add &)> m = &Add::n;
  std::cout << m(Add{4}) << (m.target_type() == typeid(int Add::*)) << '\n';
}
