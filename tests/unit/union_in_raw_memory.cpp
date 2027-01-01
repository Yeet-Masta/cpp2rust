// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
// A union in raw memory with a member whose copy constructor is not trivial.
struct U16 {
  unsigned char v[2];
  operator unsigned() const { return v[0] << 8 | v[1]; }
};
struct Rec {
  U16 sel;
  U16 off;
  Rec() {}
  Rec(const Rec &o) { *this = o; }
  void operator=(const Rec &o) {
    sel = o.sel;
    off = o.off;
  }
};
struct F4 {
  U16 format;
  U16 length;
  U16 x[2];
};
struct F14 {
  U16 format;
  U16 count;
  Rec recs[1];
};
struct Sub {
  union {
    U16 format;
    F4 f4;
    F14 f14;
  } u;
};
const char data[] = "\0\1\0\4\0\10\1\2\0\3\0\16\0\1\0\7\0\11";
int main() {
  const Sub *s = reinterpret_cast<const Sub *>(data + 2);
  std::printf("%u %u %u %u\n", (unsigned)s->u.format, (unsigned)s->u.f4.length,
              (unsigned)s->u.f4.x[0], (unsigned)s->u.f4.x[1]);
  const Sub *t = reinterpret_cast<const Sub *>(data + 10);
  if (t->u.format == 14) {
    const F14 *f = &t->u.f14;
    std::printf("%u %u %u\n", (unsigned)f->count, (unsigned)f->recs[0].sel,
                (unsigned)f->recs[0].off);
  }
  Rec r(t->u.f14.recs[0]);
  std::printf("%u\n", (unsigned)r.off);
}
