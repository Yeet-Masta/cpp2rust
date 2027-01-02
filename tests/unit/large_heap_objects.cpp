// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Heap objects that are larger than the stack.

#include <cstdio>
#include <memory>
#include <vector>
struct Seg {
  long long t[1 << 18];
  int lazy[1 << 18];
  int n = 5;
  Seg() { t[7] = 3; }
};
int main() {
  std::unique_ptr<Seg> u(new Seg), w(new Seg());
  printf("%d\n", u->n);
  struct P {
    int a[2000000];
  };
  P *p = new P, *q = new P();
  auto *r = new P[2];
  r[1].a[3] = 2;
  printf("%d\n", q->a[5] + r[1].a[3]);
  delete p;
  delete q;
  delete[] r;
  int *b = new int[5000000]();
  printf("%d\n", b[9]);
  delete[] b;
}
