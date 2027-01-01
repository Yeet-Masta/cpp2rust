// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
typedef union {
  int val;
  struct {
    int v;
    short d;
  } s;
} Slot;
typedef union {
  Slot *p;
  long offset;
} SlotRef;
struct state {
  SlotRef top;
  Slot stack[8];
};
#define s2v(o) (&(o)->val)
static void put(struct state *L, int v) {
  s2v(L->top.p)[0] = v;
  L->top.p++;
}
int main(void) {
  struct state st;
  struct state *L = &st;
  L->top.p = L->stack;
  for (int i = 0; i < 5; ++i)
    put(L, i * i);
  int *a = s2v(--L->top.p);
  printf("%d\n", *a);
  int *b = s2v(L->top.p--);
  printf("%d\n", *b);
  int *c = &(L->top.p -= 1)->val;
  printf("%d\n", *c);
  printf("%d\n", (--L->top.p)->val);
  unsigned s = 5;
  char buf[4];
  for (int i = 0; i < 3; ++i)
    buf[i] = "abcdef"[(s + i) % 6];
  buf[3] = 0;
  char d = 2 ["xyz"];
  const char *t = &"hello"[2];
  printf("%s %c %s %c\n", buf, d, t, *"q");
}
