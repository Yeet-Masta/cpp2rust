// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers bound to references to pointers to const.

#include <cstdio>
#include <utility>
struct G {
  int v;
};
struct Ser {
  G o{3};
  template <class... Ts> const G &ser(int k, Ts &&...ds) {
    return copy(std::forward<Ts>(ds)...);
  }
  const G &copy(const G *const &base, int add = 1) {
    o.v = base->v + add;
    return o;
  }
};
template <class T> int twice(const T *const &p) { return p->v * 2; }
int rv(const G *&&p) { return p->v; }
struct Offs {
  int x;
  template <class... Ts> bool go(Ser *s, const void *b, Ts &&...ds) {
    return s->ser(x, std::forward<Ts>(ds)...).v > 3;
  }
};
int main() {
  G g{4};
  G *p = &g;
  Ser s;
  std::printf("%d %d %d\n", s.ser(1, p).v, s.ser(1, p, 5).v, twice(p));
  std::printf("%d %d\n", rv(&g), rv(&g));
  Offs f{1};
  std::printf("%d\n", f.go(&s, &g, p));
  std::printf("%d\n", f.go(&s, &g, &g, 2));
}
