// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Calls of destructors that are trivial, and pointers to const out of
// references.

#include <cstdio>
#include <cstdlib>
#include <new>
struct T {
  int a;
};
struct N {
  int *p;
  ~N() { (*p)++; }
};
template <class X> struct Vec {
  X *a;
  int n = 0;
  Vec() : a((X *)std::malloc(8 * sizeof(X))) {}
  ~Vec() { fini(); }
  X *push(const X &x) { return new (&a[n++]) X(x); }
  void fini() {
    X *p = a + n - 1;
    for (int i = n; i; i--)
      p--->~X();
    n = 0;
    std::free(a);
  }
  void pop() {
    if (n) {
      n--;
      a[n].~X();
    }
  }
  X &tail() { return a[n - 1]; }
  X *begin() { return a; }
};
template <class V> struct M {
  V v{};
  bool has(int k, V **vp = nullptr) {
    if (k) {
      if (vp)
        *vp = &v;
      return true;
    }
    return false;
  }
  bool has(int k, const V **vp) const {
    if (vp)
      *vp = &v;
    return k;
  }
  bool any(const V **vp) {
    if (vp)
      *vp = &v;
    return true;
  }
};
int main() {
  int c = 0;
  {
    Vec<T> v;
    v.push(T{1});
    v.push(T{2});
    v.pop();
    std::printf("%d\n", v.tail().a);
    Vec<N> w;
    w.push(N{&c});
    w.push(N{&c});
    std::printf("%d\n", c);
    w.pop();
    std::printf("%d\n", c);
    Vec<int> i;
    i.push(3);
    i.pop();
    Vec<T *> q;
    T t{4};
    q.push(&t);
    T *const &key = q.tail();
    const T *const *k2 = &key;
    const T *const *k3 = &q.tail();
    std::printf("%d %d\n", (*k2)->a, (*k3)->a);
  }
  std::printf("%d\n", c);
  M<unsigned> m;
  const unsigned *u;
  unsigned *u2;
  m.any(&u);
  std::printf("%u\n", *u);
  m.has(1, &u2);
  *u2 = 5;
  std::printf("%u\n", *u);
}
