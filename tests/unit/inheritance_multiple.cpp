#include <cstdio>
class B {
protected:
  int x;

public:
  B(int v) : x(v) {}
  int get() const { return x; }
};
class D : public B {
  int y;

public:
  D(int a, int b) : B(a), y(b) { x += 1; }
  int get2() const { return get() * 10 + y; }
};
int main() {
  D d(3, 4);
  D e = d;
  e = D(5, 6);
  printf("%d %d %d\n", d.get2(), e.get2(), d.get());
  return 0;
}
