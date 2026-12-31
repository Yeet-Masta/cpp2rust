// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static objects and temporaries that hold their own address.

#include <cstddef>
#include <cstdio>
#include <string>
struct Self {
  Self *p = this;
  int v = 3;
  int get() const { return p == this ? v : -1; }
};
struct CD {
  char c;
  int d;
};
struct Holder {
  const Self &r;
};
static const Self &ext = Self();
static Holder h{Self()};
struct Loop {
  Loop *next;
  int v;
};
extern Loop b;
Loop a = {&b, 1};
Loop b = {&a, 2};
int self = sizeof(self) + 1;
struct SI {
  SI *me;
};
SI si = {&si};
void *vp = &vp;
int main() {
  std::printf("%d %d %d %d %d %d\n", ext.get(), h.r.get(), a.next->v, b.next->v,
              self, si.me == &si);
  std::printf("%d\n", vp == &vp);
  std::printf("%zu\n", offsetof(CD, d));
  static SI lsi = {&lsi};
  std::printf("%d\n", lsi.me == &lsi);
  return 0;
}
