// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// An interface that is only used through references.
#include <cstdio>
struct Outer {
  struct V {
    virtual ~V() = default;
    virtual int f(int) = 0;
  };
  struct A : V {
    int k;
    A(int k) : k(k) {}
    int f(int v) override { return v + k; }
  };
  struct H {
    int p;
  };
};
static int call(Outer::V &v) { return v.f(1); }
int main() {
  Outer::A a(3);
  Outer::V &v = a;
  std::printf("%d %d\n", v.f(4), call(a));
}
