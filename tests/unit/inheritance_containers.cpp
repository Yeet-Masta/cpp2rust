#include <cstdio>
struct A {
  int a = 1;
  int fa() { return a; }
};
struct B {
  int b = 2;
  int fb() { return b; }
};
struct C : A, B {
  int c = 3;
};
int main() {
  C c;
  B *b = &c;
  b->b = 9;
  A &a = c;
  a.a = 4;
  printf("%d %d %d %d\n", c.a, c.b, c.fa(), b->fb());
  C *d = static_cast<C *>(b);
  printf("%d %d\n", d->c, (void *)b == (void *)&c);
  return 0;
}
