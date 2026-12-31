// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static local variables are initialized when their declarations are passed.

#include <cstdio>
#include <string>
struct T {
  const char *n;
  T(const char *n) : n(n) { printf("+%s ", n); }
  ~T() { printf("-%s ", n); }
};
int side(int v) {
  printf("side%d ", v);
  return v;
}
T &use() {
  static T t("used");
  printf("body ");
  return t;
}
void unused() {
  static T t("unused");
  static int x = side(3);
  printf("in ");
}
void order(bool b) {
  if (b) {
    static T a("a");
    static T c("c");
    printf("%s%s ", c.n, a.n);
  }
  printf("end ");
}
struct Node {
  Node *self;
  int v;
  Node(Node *s, int v) : self(s), v(v) { printf("node "); }
};
int chain(int start) {
  static Node n(&n, side(start));
  return n.self->v + (n.self == &n);
}
int selfp(int s) {
  static struct {
    void *p;
    int k;
  } q = {&q, side(s)};
  return q.k + (q.p == &q);
}
void thr() {
  static int n = 0;
  static T t = [] {
    if (n++ == 0)
      throw 1;
    return T("retry");
  }();
  printf("%s ", t.n);
}
int loop() {
  int r = 0;
  for (int i = 5; i < 8; ++i) {
    static int first = side(i);
    r += first;
  }
  return r;
}
int main() {
  use();
  use();
  unused();
  unused();
  order(false);
  order(true);
  order(true);
  printf("%d %d ", chain(4), chain(5));
  printf("%d %d ", selfp(7), selfp(8));
  try {
    thr();
  } catch (int) {
    printf("caught ");
  }
  thr();
  printf("%d\n", loop());
}
