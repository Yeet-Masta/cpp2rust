// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers and references to functions, members, bases and pointers.

#include <cstdio>
static int count;
struct foo {
  int x;
  foo() { x = count++; }
  virtual ~foo() {
    printf("%d ", x);
    --count;
  }
};
struct B {
  int k = 3;
  virtual void print() const { printf("B%d\n", k); }
};
struct D : B {
  void print() const { printf("D\n"); }
  B compute() const;
  B same() const {
    B s(*const_cast<D *>(this));
    return s;
  }
};
B D::compute() const {
  B sub(*(B *)this);
  return sub;
}
char *cp = (char *)"abc";
struct Base {
  int b = 1;
};
struct Mid : Base {
  int m = 2;
};
struct Der : Mid {
  int d = 3;
  int paint() { return d; }
};
typedef int (Base::*PB)();
typedef int (Mid::*PM)();
struct Ent {
  int id;
  PB p;
};
Ent ents[] = {{1, (PB)(PM)&Der::paint},
              {2, 0},
              {3, static_cast<PB>(static_cast<PM>(&Der::paint))}};
int f() {
  static int n;
  return ++n;
}
int (&rf)() = f;
int bar(int i = rf()) { return i; }
void *gp;
int main() {
  {
    foo a[2][2];
  }
  printf("%d\n", count);
  D d;
  d.compute().print();
  d.same().print();
  char **cpp0 = new char *(cp);
  new char *(cp);
  puts(*cpp0);
  Der r;
  printf("%d %d %d\n", (r.*ents[0].p)(), ents[1].p == 0, (r.*ents[2].p)());
  printf("%d %d %d\n", bar(), rf(), bar());
  int (Der::*np)() = 0;
  bool b = np;
  printf("%d %d\n", b, !(int (Der::*)())0);
  gp = &r;
  void *q = gp;
  printf("%d\n", q == gp);
}
