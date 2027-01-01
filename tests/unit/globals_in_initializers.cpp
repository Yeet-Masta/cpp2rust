// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Initializers whose functions use the variable that is initialized.

#include <cstdio>
struct Obj;
extern Obj *inst;
struct Obj {
  int n;
  Obj();
  virtual ~Obj() {}
  virtual void hi() { printf("hi %d\n", n); }
};
int counter;
int next() { return ++counter; }
struct Reg {
  static Reg *list;
  Reg *nx;
  int id;
  Reg(int i) : nx(list), id(i) { list = this; }
};
Obj::Obj() : n(next()) {
  inst = this;
  inst->n += 10;
}
Obj *inst = new Obj;
struct Self {
  Self *me;
  int v;
  Self();
  void set();
};
extern Self self;
Self::Self() : v(5) { set(); }
void Self::set() {
  self.v++;
  me = &self;
}
Self self;
Reg *Reg::list = nullptr;
Reg r1(1), r2(2);
struct D1;
struct C1;
extern D1 gd;
extern C1 gc;
struct C1 {
  int mp;
  C1();
};
struct D1 {
  int count;
  D1();
};
C1::C1() : mp(3) { gd.count++; }
D1::D1() : count(0) {
  if (gc.mp != 0)
    printf("bad\n");
}
D1 gd;
C1 gc;
int main() {
  inst->hi();
  printf("%d %d\n", self.v, self.me == &self);
  for (Reg *r = Reg::list; r; r = r->nx)
    printf("reg %d\n", r->id);
  printf("%d %d\n", gd.count, gc.mp);
}
