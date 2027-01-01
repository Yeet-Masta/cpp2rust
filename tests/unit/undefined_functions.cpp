// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions and variables that no file defines, and that no one calls or reads.

#include <cstdio>
extern "C" int missing(int a, const char *b);
extern int absent;
extern const char *const names[3];
struct Thing {
  int x;
  Thing() : x(1) {}
  Thing(int, int);
  int lost(int k) const;
  static Thing make();
  template <class T> T gone(T t);
  void operator()(int);
  int used() const { return x; }
};
template <class T> T never(T t);
struct Opaque;
void release(Opaque *o);
inline int unused(Thing &t) {
  Thing u(1, 2);
  t(3);
  release(nullptr);
  return missing(absent, names[1]) + t.lost(2) + Thing::make().x + t.gone(1) +
         never(4);
}
template <class T> struct Box {
  T t;
  int go() { return hidden(t); }
  int hidden(T);
  int ok() { return 1; }
};
inline int also(Box<int> &b) { return b.go(); }

int main(int argc, char **) {
  Thing t;
  if (argc > 50) {
    Box<int> b{1};
  }
  std::printf("%d\n", t.used());
}
struct Full {
  int v;
  Full();
  ~Full() {}
};
extern Full full;
extern Full fulls[2];
struct Deep : Thing {
  Deep() {}
  Deep(const Deep &o) : Thing((Thing &)o) {}
};
inline int third() { return full.v + fulls[1].v; }
int fourth() {
  Deep d;
  d.x = 7;
  Deep e(d);
  return e.x;
}
typedef int (*Fn)(int, const char *);
template <Fn F> struct Holder {
  static constexpr Fn fn = F;
};
inline Fn held() { return Holder<missing>::fn; }
