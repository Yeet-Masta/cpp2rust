// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Inherited constructors that are templates, const assignments, and pointers to
// references.
#include <forward_list>
#include <functional>
#include <iostream>
#include <memory>
#include <unordered_set>
#include <vector>
struct D {
  int n = 4;
  void add(int k) { n += k; }
};
struct Base {
  int kind;
  template <class T> Base(T a, T b) : kind(sizeof(T)) {
    std::cout << a << b << '\n';
  }
};
struct Derived : Base {
  using Base::Base;
};
struct ConstAssign {
  mutable int v = 0;
  const ConstAssign &operator=(const ConstAssign &o) const {
    v = o.v + 1;
    return *this;
  }
};
struct HasConstAssign {
  ConstAssign a;
};
int main() {
  std::vector<int> v{0, 1, 0, 1};
  std::forward_list<int> f{3, 4, 3};
  std::unordered_set<int> a(v.begin(), v.end(), 10), b(f.begin(), f.end(), 10);
  std::cout << a.size() << b.size() << b.count(4) << '\n';
  Derived d1(1, 2), d2('a', 'b'), d3(1.5, 2.5);
  std::cout << d1.kind << d2.kind << d3.kind << '\n';
  D d, e;
  std::reference_wrapper<D> w(d), *p = &w;
  p->get().add(3);
  std::cout << (&p->get() == &d) << d.n << (*p).get().n << '\n';
  *p = e;
  std::cout << (&p->get() == &d) << (&w.get() == &e) << '\n';
  const D *cd = &d;
  D *md = &d;
  std::cout << (cd == md) << (md == cd)
            << (std::addressof(*md) == std::addressof(*cd)) << '\n';
  const ConstAssign x;
  ConstAssign y;
  y.v = 5;
  x = y;
  HasConstAssign h1, h2;
  h2.a.v = 7;
  h1 = h2;
  h2 = std::move(h1);
  std::cout << x.v << h1.a.v << h2.a.v << '\n';
}
