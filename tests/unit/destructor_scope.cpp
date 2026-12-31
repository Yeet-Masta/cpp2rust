// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
struct T {
  int id;
  T(int i) : id(i) { std::cout << "+" << id << ' '; }
  ~T() {
    std::cout << "-" << id << ' ';
    id = -1;
  }
};
struct B {
  T b{1};
  ~B() { std::cout << "B "; }
};
struct M : B {
  T t{9};
  int n;
  M(int n) : n(n) {}
  ~M() {
    T l(8);
    if (n == 1)
      return;
    if (n == 2) {
      T k(7);
      std::cout << "x ";
      return;
    }
    std::cout << "m ";
  }
};
struct V {
  T t{3};
  virtual ~V() {
    T l(2);
    std::cout << "V ";
  }
};
struct W : V {
  T w{4};
  ~W() override {
    T l(5);
    if (t.id) {
      return;
    }
  }
};
int main() {
  for (int i = 0; i < 4; i++) {
    {
      M m(i);
    }
    std::cout << '\n';
  }
  {
    W w;
  }
  V *v = new W;
  delete v;
  std::cout << '\n';
}
