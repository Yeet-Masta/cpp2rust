// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Classes derived from std::ios, and streams that are only declared.
#include <algorithm>
#include <cstdio>
#include <ios>
#include <iterator>
#include <sstream>
struct Ios : std::ios {
  using std::ios::init;
  Ios() {}
};
template <class T> struct Undefined;
template <class T> struct Base {
  Undefined<T> *u;
  virtual ~Base() {}
};
struct Derived : Base<int> {
  Derived() { u = nullptr; }
};
int main() {
  Ios i;
  i.clear();
  std::printf("%d\n", i.bad());
  Derived d;
  std::printf("%d\n", d.u == nullptr);
}
