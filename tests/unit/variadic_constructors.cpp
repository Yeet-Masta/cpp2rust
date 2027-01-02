// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Constructors with an ellipsis.
#include <cstdarg>
#include <cstdio>
struct Sum {
  int total;
  Sum(...) : total(0) {}
  Sum(int n, ...) : total(0) {
    va_list args;
    va_start(args, n);
    for (int i = 0; i < n; ++i)
      total += va_arg(args, int);
    va_end(args);
  }
};
struct Base {
  const char *name;
  double x;
  Base(const char *name, ...) : name(name), x(0) {
    va_list args;
    va_start(args, name);
    x = va_arg(args, double);
    va_end(args);
  }
};
struct Derived : Base {
  int k;
  Derived(int k) : Base("derived", 2.5 * k), k(k) {}
};
struct Any {
  int v = 7;
  Any(...) {}
};
int main() {
  Sum a, b(3, 1, 2, 3), *c = new Sum(2, 10, 20);
  Sum d{1, 5};
  Derived e(2);
  int n = 1;
  Any f, g(1), h(n++, "x", 2.5);
  printf("%d ", n);
  Any i[2];
  printf("%d %d %d %d %s %.1f %d\n", a.total, b.total, c->total, d.total,
         e.name, e.x, e.k);
  printf("%d %d %d %d\n", f.v, g.v, h.v, i[1].v);
  printf("%d\n", Sum(2, 4, 5).total);
  delete c;
}
