// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static variables whose initializers refer to them.

#include <stddef.h>
#include <stdio.h>
struct list {
  struct list *next, *prev;
};
static struct list head = {&head, &head};
#define LIST_HEAD(n) struct list n = {&(n), &(n)}
static LIST_HEAD(other);
static void add(struct list *n, struct list *h) {
  n->next = h->next;
  n->prev = h;
  h->next->prev = n;
  h->next = n;
}
struct item {
  int v;
  struct list l;
};
struct tree {
  const char *n;
  struct tree *up, *kid[2];
};
extern struct tree lf;
static struct tree rt = {"rt", 0, {&lf, 0}};
struct tree lf = {"lf", &rt, {0, 0}};
void *self = &self;
static int arr[3] = {1, 2, 3};
struct ring {
  struct ring *n;
  int k;
} rs[3] = {{&rs[1], 1}, {&rs[2], 2}, {&rs[0], 3}};
size_t sz = sizeof(sz);
char buf[4], *cur = buf + 1;
int count(struct list *h) {
  int c = 0;
  for (struct list *p = h->next; p != h; p = p->next)
    c += ((struct item *)((char *)p - offsetof(struct item, l)))->v;
  return c;
}
int once(void) {
  static struct list loc = {&loc, &loc};
  static int n;
  struct list *p = loc.next;
  return p == &loc ? ++n : -1;
}
int main(void) {
  struct item a = {5}, b = {6};
  printf("%d\n", count(&head));
  add(&a.l, &head);
  add(&b.l, &head);
  printf("%d %d\n", count(&head), count(&other));
  printf("%s %s %s\n", rt.kid[0]->n, lf.up->n, lf.up->kid[0]->up->n);
  printf("%d %zu %d\n", self == &self, sz, rs[2].n->n->k);
  printf("%d %d\n", once(), once());
  cur[0] = 'x';
  printf("%c %d\n", buf[1], arr[1]);
  return 0;
}
