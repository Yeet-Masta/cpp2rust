// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Temporaries that static references of functions are bound to.

#include <cstdio>
#include <stdexcept>
#include <string>
#include <thread>
struct B {
  virtual ~B() { std::printf("~B\n"); }
  virtual int n() const { return 0; }
};
struct D : B {
  int v;
  std::string s;
  D(int v, std::string s) : v(v), s(s) {
    if (v < 0)
      throw std::runtime_error("neg");
    std::printf("D%d\n", v);
  }
  ~D() { std::printf("~D%d %s\n", v, s.c_str()); }
  int n() const override { return v + (int)s.size(); }
};
struct R {
  const B &r;
  int k;
};
int f(int a, const std::string &s) {
  static const B &b = D(a, s + "!");
  return b.n();
}
int g(int a) {
  static R r{D(a, "agg"), a * 2};
  return r.r.n() + r.k;
}
int h(int a) {
  static const int &x = a * 3;
  static int &&y = a + 1;
  y++;
  return x * 100 + y;
}
int arr(int a) {
  static const int (&x)[3] = {a, a + 1, a + 2};
  return x[0] + x[1] * 10 + x[2] * 100;
}
int t(int a) {
  thread_local const B &b = D(a, "tl");
  return b.n();
}
const std::string &name(int i) {
  static const std::string &n = std::to_string(i) + "th";
  return n;
}
int main() {
  try {
    f(-1, "x");
  } catch (const std::exception &e) {
    std::printf("%s\n", e.what());
  }
  std::printf("%d\n", f(5, "abc"));
  std::printf("%d\n", f(7, "zz"));
  std::printf("%d\n", g(4));
  std::printf("%d\n", g(9));
  std::printf("%d\n", h(2));
  std::printf("%d\n", h(3));
  std::printf("%d\n", arr(1));
  std::printf("%d\n", arr(5));
  std::printf("%s %s\n", name(4).c_str(), name(6).c_str());
  std::thread([] {
    std::printf("%d\n", t(3));
    std::printf("%d\n", t(8));
  }).join();
  std::puts("end");
}
