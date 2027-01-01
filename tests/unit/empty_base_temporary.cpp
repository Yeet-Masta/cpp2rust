// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The empty bases of temporaries.

#include <cstdio>
template <class T> struct It {
  const T &self() const { return static_cast<const T &>(*this); }
  T &self() { return static_cast<T &>(*this); }
  int len() const { return self().n(); }
  T operator+(int k) const {
    T t = self();
    t.v += k;
    return t;
  }
  explicit operator bool() const { return self().n() != 0; }
  It &me() { return *this; }
};
struct R : It<R> {
  int v;
  R(int v) : v(v) {}
  int n() const { return v; }
};
struct Tag {
  int id() const { return 4; }
};
struct W : Tag {
  int w = 1;
};
W make() { return W(); }
R mk(int k) { return R(k); }
int use(const Tag &t) { return t.id(); }
template <class T> int total(const It<T> &i) { return i.len(); }
Tag cut(W w) { return w; }
int main() {
  std::printf("%d %d %d\n", mk(3).len(), (mk(3) + 2).len(),
              (R(1) + 1 + 1).len());
  std::printf("%d %d %d\n", make().id(), W().id(), use(make()));
  std::printf("%d %d\n", total(mk(7)), total(R(8) + 1));
  if (mk(1))
    std::puts("yes");
  Tag t = make();
  Tag u = cut(W());
  std::printf("%d %d %d\n", t.id(), u.id(), Tag(W()).id());
  int s = mk(2).me().len();
  std::printf("%d\n", s);
}
