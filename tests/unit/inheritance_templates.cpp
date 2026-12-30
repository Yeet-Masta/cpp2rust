#include <cstdio>
#include <string>
#include <vector>
// deeper chains, null casts, arrays, containers of derived, by-value slicing,
// aggregate, using, hiding
struct A {
  int a;
  std::string name;
  A(int a, std::string n) : a(a), name(n) {}
  int id() const { return a; }
};
struct B : A {
  int b;
  B(int x) : A(x, "B"), b(x * 2) {}
  int id() const { return A::id() * 100 + b; }
  using A::name;
};
struct C : B {
  int a;
  C() : B(7), a(3) {}
  int both() const { return a * 1000 + A::a; }
};
struct P {
  int x, y;
};
struct Q : P {
  int z;
};
struct Q2 : P {
  int z = 5;
  int w = 6;
};
struct Empty {};
struct F : Empty {
  int v;
};
A *up(C *c) { return c; }
int sum(const P *p) { return p ? p->x + p->y : -1; }
template <class T> struct Base {
  T v;
  T get() const { return v; }
  T twice() { return get() + get(); }
};
template <class T> struct Der : Base<T> {
  T thrice() { return this->twice() + this->v; }
};
int main() {
  C c;
  printf("%d %d %d %s\n", c.id(), c.both(), c.A::id(), c.name.c_str());
  A *a = up(&c);
  a->a = 9;
  a->name += "!";
  printf("%d %d %s %d\n", c.id(), c.both(), c.name.c_str(),
         static_cast<C *>(a)->a);
  A *n = up(nullptr);
  printf("%d\n", n == nullptr);
  Q q{{1, 2}, 3};
  Q r{4, 5, 6};
  Q2 t{{1, 1}};
  printf("%d %d %d %d\n", q.x + q.z, r.y + r.z, sum(&q), t.x + t.z + t.w);
  Q arr[3] = {{{1, 2}, 3}, {{4, 5}, 6}, {{7, 8}, 9}};
  int s = 0;
  for (auto &e : arr) {
    P &p = e;
    s += p.x * p.y;
    p.x++;
  }
  printf("%d %d\n", s, arr[2].x);
  std::vector<Q> v(2);
  v[1].x = 8;
  v[1].z = 2;
  P *pp = &v[1];
  pp->y = 3;
  printf("%d %d\n", sum(pp), static_cast<Q *>(pp)->z);
  P sl = v[1];
  sl.x = 100;
  printf("%d %d\n", sl.x, v[1].x);
  F f;
  f.v = 3;
  Empty &e = f;
  (void)e;
  printf("%d\n", f.v);
  Der<int> d;
  d.v = 5;
  printf("%d\n", d.thrice());
  Der<double> dd;
  dd.v = 1.5;
  printf("%.1f\n", dd.thrice());
  C *h = new C;
  A *ha = h;
  ha->a = 1;
  printf("%d\n", h->both());
  delete h;
  const C cc;
  const A &ca = cc;
  printf("%d\n", ca.id());
  C c2 = c;
  c2.A::a = 50;
  printf("%d %d\n", c.A::a, c2.A::a);
  c2 = c;
  printf("%d\n", c2.A::a);
  c2 = std::move(c);
  printf("%s\n", c2.name.c_str());
}
