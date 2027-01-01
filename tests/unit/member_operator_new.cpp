// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Pools, arrays, and other uses of the operators new and delete of classes.
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <new>
#include <string>
#include <vector>
template <class T> struct Pooled {
  static int reused;
  static void *list;
  static void *operator new(std::size_t n) {
    if (list) {
      void *p = list;
      list = *static_cast<void **>(p);
      ++reused;
      return p;
    }
    return std::malloc(n < sizeof(void *) ? sizeof(void *) : n);
  }
  static void operator delete(void *p, std::size_t n) {
    std::printf("pool %zu\n", n);
    *static_cast<void **>(p) = list;
    list = p;
  }
};
template <class T> void *Pooled<T>::list = nullptr;
template <class T> int Pooled<T>::reused = 0;
struct Item : Pooled<Item> {
  std::string name;
  int k;
  Item(std::string n, int k) : name(std::move(n)), k(k) {}
  ~Item() { std::printf("~Item %s\n", name.c_str()); }
};
struct Shape {
  virtual ~Shape() { std::printf("~Shape\n"); }
  virtual int area() const = 0;
  static void *operator new(std::size_t n) {
    std::printf("shape new %zu\n", n);
    return ::operator new(n);
  }
  static void operator delete(void *p, std::size_t n) {
    std::printf("shape delete %zu\n", n);
    ::operator delete(p);
  }
};
struct Sq : Shape {
  int a;
  Sq(int a) : a(a) {}
  int area() const override { return a * a; }
  ~Sq() override { std::printf("~Sq\n"); }
};
struct Rect : Shape {
  int a, b, c;
  Rect(int a, int b) : a(a), b(b), c(0) {}
  int area() const override { return a * b; }
};
struct Arr {
  int v = 5;
  std::string s = "x";
  ~Arr() { std::printf("~Arr %d\n", v); }
  static void *operator new[](std::size_t n) {
    std::printf("arr new %d\n", n >= 3 * sizeof(Arr));
    return std::malloc(n);
  }
  static void operator delete[](void *p) {
    std::printf("arr delete\n");
    std::free(p);
  }
};
struct Thrower {
  int x;
  Thrower(int v) : x(v) {
    if (v < 0)
      throw v;
  }
  static void *operator new(std::size_t n) {
    std::printf("t new\n");
    return std::malloc(n);
  }
  static void operator delete(void *p) {
    std::printf("t delete\n");
    std::free(p);
  }
};
struct Maybe {
  int x = 3;
  static bool fail;
  static void *operator new(std::size_t n) noexcept {
    return fail ? nullptr : std::malloc(n);
  }
  static void operator delete(void *p) { std::free(p); }
};
bool Maybe::fail = false;
struct Self {
  int n;
  static void operator delete(Self *p, std::destroying_delete_t) {
    std::printf("destroying %d\n", p->n);
    p->~Self();
    ::operator delete(p);
  }
  ~Self() { std::printf("~Self\n"); }
};
struct alignas(64) Wide {
  int w[20];
  static void *operator new(std::size_t n, std::align_val_t a) {
    std::printf("wide %zu %zu\n", n, static_cast<std::size_t>(a));
    return ::operator new(n, a);
  }
  static void operator delete(void *p, std::align_val_t a) {
    std::printf("wide del %zu\n", static_cast<std::size_t>(a));
    ::operator delete(p, a);
  }
};
struct P {
  int a, b;
};
int main() {
  Item *i = new Item("one", 1);
  Item *j = new Item("two", 2);
  delete i;
  Item *k = new Item("three", 3);
  std::printf("%d %s %d\n", Item::reused, k->name.c_str(), j->k);
  delete j;
  delete k;
  std::vector<Shape *> v;
  v.push_back(new Sq(3));
  v.push_back(new Rect(2, 5));
  for (Shape *s : v)
    std::printf("%d\n", s->area());
  for (Shape *s : v)
    delete s;
  {
    std::unique_ptr<Shape> u(new Sq(4));
    std::printf("%d\n", u->area());
  }
  {
    auto u = std::make_unique<Item>("four", 4);
    std::printf("%d\n", u->k);
  }
  Arr *a = new Arr[3];
  a[1].v = 7;
  a[2].s += "yz";
  std::printf("%d %s\n", a[1].v, a[2].s.c_str());
  delete[] a;
  try {
    new Thrower(-4);
  } catch (int e) {
    std::printf("caught %d\n", e);
  }
  Thrower *t = new Thrower(4);
  delete t;
  Maybe *m = new Maybe;
  std::printf("%d\n", m->x);
  delete m;
  Maybe::fail = true;
  m = new Maybe;
  std::printf("%d\n", m == nullptr);
  delete m;
  Self *s = new Self{9};
  delete s;
  Wide *w = new Wide();
  w->w[3] = 4;
  std::printf("%d %d\n", w->w[3], w->w[19]);
  delete w;
  alignas(8) char buf[256];
  P *q = new (buf) P[4]{{1, 2}, {3}};
  std::printf("%d %d %d\n", q[0].b, q[1].a, q[3].b);
  int *z = new (buf) int[5]();
  std::printf("%d\n", z[4]);
  int (*g)[3] = new (buf) int[2][3]{{1, 2, 3}, {4, 5}};
  std::printf("%d %d\n", g[1][1], g[1][2]);
  const Thrower *c = new const Thrower(8);
  delete c;
}
