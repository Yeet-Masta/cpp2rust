// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
// Copies of an indirect base of an object that can't be copied.
struct Off {
  unsigned v = 0;
  unsigned char w[2] = {1, 2};
  Off &operator=(unsigned x) {
    v = x;
    w[1] = x;
    return *this;
  }
  operator unsigned() const { return v + w[1]; }
};
struct Num : Off {
  unsigned twice() const { return 2 * v; }
};
template <class T> struct To : Num {
  To() = default;
  To(const To &) = delete;
  To &operator=(const To &) = delete;
  To &operator=(unsigned x) {
    v = x;
    return *this;
  }
};
struct Rec {
  int tag = 3;
  To<int> a;
  To<char> b;
  Rec() {}
  Rec(const Rec &o) { *this = o; }
  void operator=(const Rec &o) {
    tag = o.tag;
    Off x = o.a;
    a = x;
    x = o.b;
    b = x;
  }
};
int main() {
  Rec r;
  r.a = 5;
  r.b = 6;
  Rec s(r);
  std::printf("%u %u\n", s.a.v, s.b.twice());
  To<int> t;
  t = 7;
  Off o = t;
  o = t;
  const Rec *p = &s;
  Off q = p->b;
  Off list[2] = {t, p->a};
  std::printf("%u %u %u %u\n", o.v, q.v, list[0].v, list[1].v);
}
