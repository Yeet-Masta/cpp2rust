#include <cstdio>
struct T {
  const char *n;
  T(const char *n) : n(n) { printf("+%s ", n); }
  T(const T &o) : n(o.n) { printf("c%s ", n); }
  T(T &&o) : n(o.n) { printf("m%s ", n); }
  T &operator=(const T &o) {
    printf("=%s ", o.n);
    n = o.n;
    return *this;
  }
  ~T() { printf("-%s ", n); }
};
struct X : T {
  T m;
  X() : T("X"), m("xm") { printf("X() "); }
  ~X() { printf("~X "); }
};
struct Y : X {
  T k{"yk"};
  int v = 1;
  Y() { printf("Y() "); }
  Y(const Y &o) = default;
  Y &operator=(const Y &) = default;
};
struct L {
  int l = 0;
  L() { printf("L "); }
  ~L() { printf("~L "); }
};
struct R {
  int r = 0;
  R() { printf("R "); }
  ~R() { printf("~R "); }
};
struct LR : R, L {
  T t{"t"};
  LR() { printf("LR "); }
  ~LR() { printf("~LR "); }
};
Y make() {
  Y y;
  y.v = 4;
  return y;
}
void byval(X x) { printf("in "); }
int main() {
  {
    Y a;
    printf("\n");
    Y b = a;
    printf("\n");
    b = a;
    printf("\n");
  }
  printf("\n");
  {
    LR lr;
    L *l = &lr;
    l->l = 3;
    printf("%d ", lr.l);
  }
  printf("\n");
  {
    Y y;
    printf("| ");
    byval(y);
  }
  printf("\n");
  Y *p = new Y;
  delete p;
  printf("\n");
  {
    Y arr[2];
  }
  printf("\n");
}
