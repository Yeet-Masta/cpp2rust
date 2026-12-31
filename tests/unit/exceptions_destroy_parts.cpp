// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The parts of an object or an array that are constructed are destroyed if
// the construction of another one throws.

#include <cstdio>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>
struct X {
  int i;
  X(int i) : i(i) {
    if (i == 3)
      throw 3;
  }
  X(const X &o) : i(o.i + 10) {
    if (o.i == 5)
      throw 5;
  }
  ~X() { std::printf("~%d ", i); }
};
struct Ag {
  X a, b;
};
struct Ag2 {
  X x[3];
  std::string s;
};
void f(X, X) {}
int g(const X &, const X &) { return 0; }
template <class F> void t(F f) {
  try {
    f();
    std::printf("ok\n");
  } catch (int i) {
    std::printf("| %d\n", i);
  } catch (std::exception &e) {
    std::printf("| %s\n", e.what());
  }
}
struct Mem {
  X x[2];
  X y;
  Mem() : x{1, 2}, y(3) {}
};
struct Dt {
  X q{8};
  ~Dt() noexcept(false) {
    X l(7);
    if (q.i == 8) {
      return;
    }
  }
};
struct Dm {
  X q{8};
  struct I {
    ~I() noexcept(false) { throw 4; }
  } i;
  X r{9};
};
int main() {
  t([] { X a[3] = {1, 2, 3}; });
  t([] { X a[2][2] = {{1, 2}, {4, 3}}; });
  t([] { Ag a{1, 3}; });
  t([] { Ag2 a{{1, 2, 3}, "x"}; });
  t([] { Ag2 a{{1, 2, 4}, "x"}; });
  t([] { f(1, 2); });
  t([] { g(1, 3); });
  t([] {
    X x(5);
    X y[2] = {X(1), x};
  });
  t([] { Mem m; });
  t([] { Dt d; });
  t([] { Dm d; });
  t([] {
    auto *p = new X[3]{1, 2, 3};
    delete[] p;
  });
  t([] { auto p = std::make_unique<Mem>(); });
  t([] {
    std::vector<X> v;
    v.reserve(4);
    v.emplace_back(1);
    v.emplace_back(2);
    v.emplace_back(3);
  });
  t([] {
    X x(5);
    auto l = [x] { return x.i; };
    std::printf("%d", l());
  });
  return 0;
}
