#include <cstdio>
#include <utility>
template <class F> int g(F &&f) { return f(2); }
struct W {
  int v;
  template <class F> W(F &&f) : v(f(3)) {}
};
template <class F> struct H {
  F f;
  H(F &&x) : f(std::move(x)) {}
};
template <class F> int h(F &&f) {
  H<F> *p = new H<F>(std::forward<F>(f));
  int r = p->f(5);
  delete p;
  return r;
}
int main() {
  int k = 1;
  printf("%d\n", g([](int x) { return -x; }));
  printf("%d\n", g([&k](int x) { return k + x; }));
  W w([](int x) { return x; });
  W z = [&k](int x) { return x + k; };
  printf("%d %d\n", w.v, z.v);
  printf("%d\n", h([k](int x) { return x * k; }));
  return 0;
}
