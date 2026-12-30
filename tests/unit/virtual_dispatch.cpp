#include <cstdio>
struct B {
  int x = 1;
  virtual ~B() {}
  virtual int f() { return x; }
  int g() { return f() + 100; }
};
struct D : B {
  int y = 2;
  int f() override { return x + y; }
};
struct E : D {
  int f() override { return D::f() * 10; }
};
int call(B &b) { return b.f(); }
int main() {
  B b;
  D d;
  E e;
  B *p[3] = {&b, &d, &e};
  for (int i = 0; i < 3; i++)
    printf("%d %d %d\n", p[i]->f(), call(*p[i]), p[i]->g());
  return 0;
}
