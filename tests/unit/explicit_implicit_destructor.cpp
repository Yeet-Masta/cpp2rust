// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Calls of destructors that are implicit.

#include <cstdio>
#include <cstdlib>
#include <memory>
#include <new>
struct N {
  int *p = nullptr;
  N() {}
  N(int *q) : p(q) {}
  N(N &&o) noexcept : p(o.p) { o.p = nullptr; }
  ~N() {
    if (p)
      (*p)++;
  }
};
struct W {
  N a;
  int x = 3;
  N b;
  W() = default;
  W(const W &) = delete;
  W(W &&) = default;
};
struct V : W {
  N c;
};
template <class X> struct Vec {
  X *a;
  int n = 0;
  Vec() : a((X *)std::malloc(8 * sizeof(X))) {}
  ~Vec() {
    X *p = a + n - 1;
    for (int i = n; i; i--)
      p--->~X();
    std::free(a);
  }
  X *add() { return new (std::addressof(a[n++])) X(); }
  void pop() { a[--n].~X(); }
  const X *last() const { return std::addressof(a[n - 1]); }
  void get(const X **out) { *out = std::addressof(a[n - 1]); }
};
int main() {
  int c = 0;
  {
    Vec<W> v;
    v.add()->a.p = &c;
    v.add()->b.p = &c;
    const W *w;
    v.get(&w);
    std::printf("%d %d\n", w->x, v.last()->x);
    v.pop();
    std::printf("%d\n", c);
  }
  std::printf("%d\n", c);
  {
    Vec<V> v;
    V *q = v.add();
    q->a.p = q->b.p = q->c.p = &c;
  }
  std::printf("%d\n", c);
  Vec<int> i;
  *i.add() = 4;
  const int *r;
  i.get(&r);
  std::printf("%d\n", *r);
}
