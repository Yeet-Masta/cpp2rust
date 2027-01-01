// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Operators new with arguments of the program, and those of a class.
#include <cstdio>
#include <cstdlib>
#include <new>
struct Tag {};
inline void *operator new(size_t, const Tag &, void *p) { return p; }
inline void operator delete(void *, const Tag &, void *) {}
struct Arena {
  alignas(16) char data[1024];
  size_t used = 0;
  void *take(size_t n) {
    void *p = data + used;
    used += (n + 15) / 16 * 16;
    return p;
  }
};
void *operator new(size_t n, Arena &a) {
  std::printf("arena %zu\n", n);
  return a.take(n);
}
void *operator new[](size_t n, Arena &a) {
  std::printf("arena[] %zu\n", n);
  return a.take(n);
}
void operator delete(void *, Arena &) {}
void operator delete[](void *, Arena &) {}
struct Counted {
  int x;
  int y;
  Counted(int v) : x(v), y(v * 2) {}
  ~Counted() { std::printf("~%d\n", x); }
  static int live;
  static void *operator new(size_t n) {
    ++live;
    std::printf("new %zu\n", n);
    return std::malloc(n);
  }
  static void operator delete(void *p) {
    --live;
    std::printf("delete\n");
    std::free(p);
  }
};
int Counted::live = 0;
struct Derived : Counted {
  double d = 1.5;
  Derived() : Counted(7) {}
};
struct Node {
  int v;
  Node *next;
};
template <class T> T *make() {
  T *p = static_cast<T *>(std::malloc(sizeof(T)));
  ::new (Tag(), static_cast<void *>(p)) T();
  return p;
}
int main() {
  Node *n = make<Node>();
  n->v = 3;
  std::printf("%d %d\n", n->v, n->next == nullptr);
  std::free(n);
  Arena a;
  Node *m = new (a) Node{4, nullptr};
  Node *k = new (a) Node{5, m};
  std::printf("%d %d %zu\n", k->v, k->next->v, a.used);
  int *q = new (a) int[4]{1, 2, 3, 4};
  std::printf("%d %zu\n", q[3], a.used);
  Counted *c = new Counted(9);
  std::printf("%d %d\n", c->y, Counted::live);
  delete c;
  std::printf("%d\n", Counted::live);
  Derived *d = new Derived;
  std::printf("%g\n", d->d);
  delete d;
  Counted *g = ::new Counted(1);
  ::delete g;
  int *z = new (std::nothrow) int(3);
  std::printf("%d\n", *z);
  delete z;
}
