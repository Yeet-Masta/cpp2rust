// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _XOPEN_SOURCE 500
#include <stdio.h>
#include <sys/time.h>
struct page {
  int v;
  struct page *next, *prev;
  int a[3];
};
struct cache {
  struct page *first;
};
int main(void) {
  struct page x = {1}, y = {2}, z = {3};
  struct cache c = {&x}, *pc = &c;
  struct page **pp = &pc->first, *p = &y;
  (p->next = *pp)->prev = p;
  *pp = p;
  printf("%d %d\n", y.next->v, x.prev->v);
  (p = &z)->v = 5;
  (p->next = &x)->a[1] = 8;
  (pc->first = p)->v += 2;
  printf("%d %d %d\n", z.v, x.a[1], c.first->v);
  int i = (p->prev = &y)->v;
  (p->prev = &y)->a[2]++;
  int *q = (p = &x)->a;
  q[0] = 4;
  *(q = y.a) = 6;
  (q = y.a)[1] = 7;
  printf("%d %d %d %d %d\n", i, y.a[2], x.a[0], y.a[0], y.a[1]);
  (--p, p = &y)->v = 11;
  (i ? &x : &y)->v = 12;
  (p += 0)->v++;
  printf("%d %d\n", y.v, x.v);
  struct timeval tv;
  printf("%d\n", gettimeofday(&tv, 0));
  return 0;
}
