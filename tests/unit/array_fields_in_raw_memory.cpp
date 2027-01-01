// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays of objects in an object that is constructed in allocated memory.
#include <cstdio>
#include <cstdlib>
#include <new>
struct Key {
  int cur, next;
  bool lock;
  Key() {
    cur = next = -1;
    lock = false;
  }
};
struct Buf {
  float *p;
  int n;
  Buf() {
    p = nullptr;
    n = 0;
  }
  ~Buf() { std::free(p); }
};
struct Ctx {
  int a;
  Key keys[5];
  Key grid[2][3];
  Buf bufs[2];
  int plain[3];
  Ctx(int x) : a(x) {
    plain[0] = 1;
    plain[1] = plain[2] = 2;
  }
};
int main() {
  Ctx *c = new (std::malloc(sizeof(Ctx))) Ctx(3);
  std::printf("%d %d %d %d\n", c->a, c->keys[4].cur, c->grid[1][2].next,
              c->bufs[1].n);
  c->keys[2].cur = 9;
  Key *k = &c->keys[1];
  ++k;
  std::printf("%d\n", k->cur);
  c->bufs[0].p = (float *)std::malloc(8);
  c->bufs[0].p[1] = 2.5f;
  std::printf("%g\n", c->bufs[0].p[1]);
  Ctx d(*c);
  d.bufs[0].p = nullptr;
  std::printf("%d\n", d.keys[2].cur);
  c->~Ctx();
  std::free(c);
}
