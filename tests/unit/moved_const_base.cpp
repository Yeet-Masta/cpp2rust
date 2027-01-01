// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Copies and moves of the base of a const object.

#include <cstdio>
#include <cstdlib>
#include <utility>
template <class S> struct SetB {
  S s{};
  SetB() = default;
  SetB(const SetB &o) : s(o.s) {}
  SetB(SetB &&o) : s(o.s) { o.s = S(); }
  SetB &operator=(const SetB &o) {
    s = o.s;
    return *this;
  }
  SetB &operator=(SetB &&o) {
    std::swap(s, o.s);
    return *this;
  }
};
struct Set : SetB<int> {
  Set() = default;
  ~Set() = default;
  Set(Set &) = default;
  Set(const Set &o) : SetB<int>(o) {}
  Set(Set &&o) : SetB<int>(std::move(o)) {}
  Set &operator=(const Set &) = default;
  Set &operator=(Set &&) = default;
};
struct Gl {
  unsigned short n;
  unsigned short a[1];
  int second() const { return n > 1 ? a[1] : -1; }
  const unsigned short *at1() const { return &a[1]; }
  int nth(int i) const { return a[i]; }
};
int main() {
  Set a;
  a.s = 4;
  Set b(a);
  const Set c(a);
  Set d(c);
  Set e(std::move(a));
  std::printf("%d %d %d %d %d\n", a.s, b.s, c.s, d.s, e.s);
  d = c;
  d = std::move(b);
  std::printf("%d %d\n", d.s, b.s);
  unsigned short buf[] = {2, 7, 9};
  const Gl *g = reinterpret_cast<const Gl *>(buf);
  std::printf("%d %d %d\n", g->second(), *g->at1(), g->nth(1));
}
