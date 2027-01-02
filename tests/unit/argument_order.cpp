// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The order of arguments, initializers and operands.

#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <string>
#include <vector>

struct B {
  int k;
  B(int k) : k(k) { printf("+B%d ", k); }
  B(const B &o) : k(o.k) { printf("cB%d ", k); }
  ~B() { printf("-B%d ", k); }
};
static int g(int x) {
  printf("g%d ", x);
  return x;
}
struct P {
  int a;
  const B &b;
  int c;
  P(int a, const B &b, int c) : a(a), b(b), c(c) { printf("P "); }
};
struct Ag {
  int a;
  B b;
  int c;
};
template <class... T> struct V {
  V(T... t) { printf("V%d ", (int)sizeof...(t)); }
};
struct F {
  const F &operator()(int x, const B &b) const {
    printf("call%d,%d ", x, b.k);
    return *this;
  }
  F operator<<(const B &b) const {
    printf("<<%d ", b.k);
    return *this;
  }
  int operator[](const B &b) const {
    printf("[%d] ", b.k);
    return b.k;
  }
  F operator,(const B &) const {
    printf(", ");
    return *this;
  }
};
static F f(int k) {
  printf("f%d ", k);
  return F();
}
static std::function<int(const B &, int)> fn(int k) {
  printf("fn%d ", k);
  return [](const B &b, int x) {
    printf("lam ");
    return b.k + x;
  };
}
int main() {
  P{g(1), B(2), g(3)};
  printf("\n");
  Ag a{g(1), B(2), g(3)};
  printf("\n");
  V<int, B, int>{g(1), B(2), g(3)};
  printf("\n");
  f(1)(g(2), B(3))(g(4), B(5));
  printf("\n");
  f(1) << B(g(2)) << B(g(3));
  printf("\n");
  f(1)[B(g(2))];
  printf("\n");
  (f(1), B(2));
  printf("\n");
  fn(1)(B(2), g(3));
  printf("\n");
  std::map<int, int> m;
  m[g(2)] = g(1);
  m[g(4)] += g(3);
  printf("\n");
  std::vector<int> v(3);
  int i = 0;
  v[i] = i++;
  printf("%d %d %d\n", v[0], v[1], i);
  i = 0;
  v[i++] += i;
  printf("%d %d\n", v[0], i);
  int arr[3]{};
  i = 0;
  arr[i] = ++i;
  printf("%d %d %d\n", arr[0], arr[1], i);
  arr[g(2)] = g(7);
  printf("%d\n", arr[2]);
  std::string s = "but I have heard it works even if you don't believe in it";
  s.replace(0, 4, "")
      .replace(s.find("even"), 4, "only")
      .replace(s.find(" don't"), 6, "");
  printf("%s\n", s.c_str());
  auto p = std::make_unique<B>(1);
  (*p).k = g(8);
  int q = (g(1), g(2));
  printf("%d %d\n", p->k, q);
  B *arrp = new B[2]{B(g(1)), B(g(2))};
  delete[] arrp;
  printf("\n");
  int w = 1;
  w = w++ + 1;
  printf("%d\n", w);
}
