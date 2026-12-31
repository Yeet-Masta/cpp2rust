// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <functional>
#include <iostream>
#include <vector>
std::vector<std::function<void()>> q;
template <class T> void add(T t) {
  q.emplace_back([t] { std::cout << t << '\n'; });
}
template <class T> struct Box {
  T v;
  std::function<T()> get() {
    return [this] { return v; };
  }
};
template <class T> auto adder(T a) {
  return [a](T b) { return a + b; };
}
int main() {
  add(1);
  add("two");
  add(3.5);
  for (auto &f : q)
    f();
  Box<int> a{4};
  Box<double> b{5.5};
  std::cout << a.get()() << b.get()() << '\n';
  std::function<int(int)> x = adder(1);
  std::function<double(double)> y = adder(1.5);
  std::cout << x(2) << y(2) << '\n';
}
