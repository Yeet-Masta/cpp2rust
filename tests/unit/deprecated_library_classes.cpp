// ADDITIONAL_COMPILE_FLAGS: -std=c++11 -Wno-deprecated-declarations
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Parts of the library that later standards remove.
#include <cstdio>
#include <functional>
#include <memory>
#include <utility>
struct Base {
  int b = 1;
  virtual ~Base() {}
};
struct Derived : public Base {
  int d = 2;
};
struct VBase {
  virtual ~VBase() { puts("~VBase"); }
};
struct VDerived : VBase {
  ~VDerived() { puts("~VDerived"); }
};
std::auto_ptr<Derived> make() { return std::auto_ptr<Derived>(new Derived); }
std::auto_ptr<VDerived> vmake() {
  return std::auto_ptr<VDerived>(new VDerived);
}
struct X {
  int f() const noexcept { return 3; }
  int g(int i) { return i; }
};
int fn(int a, long b) { return a + (int)b; }
int main() {
  std::auto_ptr<Base> p;
  p = make();
  printf("%d\n", p->b);
  std::auto_ptr<VBase> q;
  q = vmake();
  std::auto_ptr<VBase> r(vmake());
  puts("made");
  X x;
  auto b = std::bind(&X::f, &x);
  decltype(b)::result_type v = b();
  auto c = std::bind(fn, 1, std::placeholders::_1);
  decltype(c)::result_type w = c(4L);
  printf("%d %d\n", v, w);
  std::pointer_safety s = std::get_pointer_safety();
  printf("%d\n", s == std::pointer_safety::relaxed);
}
