#include <cstdio>
#include <memory>
struct A {
  int k = 1;
  ~A() { printf("~A%d ", k); }
};
int main() {
  std::unique_ptr<A> p(new A);
  auto q = std::make_unique<A>();
  q->k = 2;
  p = std::move(q);
  printf("%d\n", p->k);
  {
    std::unique_ptr<int[]> r(new int[3]);
    r[1] = 4;
    printf("%d\n", r[1]);
  }
  A *a = new A[2];
  delete[] a;
  printf("\n");
}
