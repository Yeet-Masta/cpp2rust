#include <cstdio>
struct S {
  virtual double area() const = 0;
  virtual ~S() {}
  int id;
  S(int i) : id(i) {}
  int twice() const { return id * 2; }
};
struct Q : S {
  double s;
  Q(int i, double s) : S(i), s(s) {}
  double area() const override { return s * s; }
};
int main() {
  Q q(7, 3);
  S *p = &q;
  printf("%d %.1f %d\n", p->id, p->area(), p->twice());
  return 0;
}
