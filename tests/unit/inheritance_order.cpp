#include <cstdio>
struct B {
  B() { printf("B "); }
  ~B() { printf("~B "); }
};
struct M {
  M() { printf("M "); }
  ~M() { printf("~M "); }
};
struct D : B {
  M m;
  D() { printf("D "); }
  ~D() { printf("~D "); }
};
int main() {
  {
    D d;
    printf("| ");
  }
  printf("\n");
  return 0;
}
