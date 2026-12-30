#include <cassert>
#include <cstdio>
#include <functional>
#include <vector>
struct Other {
  long pad = 1;
  int other(int x) { return x + pad; }
};
struct Base {
  int k = 2;
  virtual int v(int x) { return x + k; }
  int plain(int x) const { return x * k; }
  virtual ~Base() {}
};
struct Derived : Other, Base {
  int extra = 9;
  int v(int x) override { return x - k; }
  int own() { return extra; }
};
struct Table {
  int (Base::*handler)(int) = nullptr;
  const char *name;
};
using Method = int (Base::*)(int);
static int apply(Base &b, Method m, int x) { return (b.*m)(x); }
template <int (Base::*M)(int)> int fixed(Base *b) { return (b->*M)(10); }
template <class T, class R, class... A>
R invoke(T *t, R (T::*f)(A...), A... a) {
  return (t->*f)(a...);
}
int main() {
  Base b;
  Derived d;
  d.k = 5;
  Method m = &Base::v;
  assert(m && m != nullptr);
  printf("%d %d\n", apply(b, m, 1), apply(d, m, 1));
  int (Base::*c)(int) const = &Base::plain;
  const Base &cb = d;
  printf("%d\n", (cb.*c)(3));
  printf("%d %d\n", fixed<&Base::v>(&b), fixed<&Base::v>(&d));
  printf("%d\n", invoke(&d, &Derived::own));
  int (Derived::*dm)(int) = &Base::v;
  printf("%d\n", (d.*dm)(7));
  int (Derived::*dp)(int) = &Other::other;
  printf("%d\n", (d.*dp)(7));
  assert(m == &Base::v);
  Table t[2] = {{&Base::v, "v"}, {nullptr, "none"}};
  for (auto &e : t)
    if (e.handler)
      printf("%s %d\n", e.name, (d.*e.handler)(20));
    else
      printf("%s\n", e.name);
  int Derived::*field = &Base::k;
  printf("%d\n", d.*field);
  std::vector<Base> all(3);
  int i = 0;
  for (auto &e : all)
    e.k = i++;
  auto f = std::mem_fn(&Base::plain);
  printf("%d\n", f(all[2], 21));
  std::function<int(Base &, int)> g = &Base::v;
  printf("%d\n", g(all[1], 1));
  using namespace std::placeholders;
  auto h = std::bind(&Base::v, &d, _1);
  printf("%d\n", h(100));
  printf("%d\n", std::invoke(&Base::k, d));
}
