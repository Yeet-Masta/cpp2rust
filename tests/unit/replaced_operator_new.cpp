// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The program replaces operator new(size_t), which the other ones call.
#include <cstdio>
#include <cstdlib>
#include <new>
#include <string>
static int news = 0, deletes = 0;
static std::size_t bytes = 0;
void *operator new(std::size_t n) {
  ++news;
  bytes += n;
  if (void *p = std::malloc(n))
    return p;
  throw std::bad_alloc();
}
void operator delete(void *p) noexcept {
  ++deletes;
  std::free(p);
}
struct N {
  int v;
  N *l = nullptr, *r = nullptr;
  explicit N(int v) : v(v) {}
  ~N() {
    delete l;
    delete r;
  }
};
struct B {
  virtual ~B() {}
  virtual int f() { return 1; }
};
struct D : B {
  int q[4] = {1, 2, 3, 4};
  int f() override { return q[3]; }
};
static void insert(N *&n, int v) {
  if (!n)
    n = new N(v);
  else
    insert(v < n->v ? n->l : n->r, v);
}
static int depth(const N *n) {
  return n ? 1 + (depth(n->l) > depth(n->r) ? depth(n->l) : depth(n->r)) : 0;
}
int main() {
  N *root = nullptr;
  for (int i = 0; i < 50; ++i)
    insert(root, i * 37 % 50);
  std::printf("%d %d %d\n", depth(root), news, deletes);
  delete root;
  std::printf("%d %d %zu\n", news, deletes, bytes);
  int *a = new int[10];
  for (int i = 0; i < 10; ++i)
    a[i] = i;
  std::printf("%d %d\n", a[9], news);
  delete[] a;
  std::printf("%d\n", deletes);
  B *b = new D;
  std::printf("%d\n", b->f());
  delete b;
  std::printf("%d %d\n", news, deletes);
  void *p = ::operator new(40);
  ::operator delete(p);
  std::printf("%d %d %zu\n", news, deletes, bytes);
  double *d = new (std::nothrow) double(2.5);
  std::printf("%g %d\n", *d, news);
  delete d;
  std::printf("%d\n", deletes);
  int **pp = new int *(new int(6));
  std::printf("%d\n", **pp);
  delete *pp;
  delete pp;
  std::printf("%d %d\n", news, deletes);
}
