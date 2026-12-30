#include <cstdio>
struct B {
  int x;
  int getx() const { return x; }
  void setx(int v) { x = v; }
};
struct D : B {
  int y;
  int sum() const { return x + y; }
};
int use(const B &b) { return b.x; }
void inc(B *b) { b->x++; }
int main() {
  D d;
  d.x = 1;
  d.y = 2;
  d.setx(5);
  inc(&d);
  B *b = &d;
  b->setx(b->getx() + 1);
  B c = d;
  printf("%d %d %d %d\n", d.sum(), use(d), c.x, static_cast<D *>(b)->y);
  return 0;
}
