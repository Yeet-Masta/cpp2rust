// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
struct list_head {
  struct list_head *next, *prev;
};
#define LIST_INIT(h) ((h)->next = (h)->prev = (h))
#define container_of(p, t, m) ((t *)((char *)(p) - offsetof(t, m)))
#define list_for_each(pos, h) for (pos = (h)->next; pos != (h); pos = pos->next)
static void list_add_tail(struct list_head *n, struct list_head *h) {
  n->prev = h->prev;
  n->next = h;
  h->prev->next = n;
  h->prev = n;
}
static void list_del(struct list_head *e) {
  e->prev->next = e->next;
  e->next->prev = e->prev;
}
struct task {
  int id;
  char name[16];
  struct list_head node;
  unsigned prio : 4, state : 2;
};
typedef struct rb {
  struct rb *l, *r;
  int h;
  char key[1];
} rb;
static int h(rb *n) { return n ? n->h : 0; }
static void up(rb *n) {
  int a = h(n->l), b = h(n->r);
  n->h = (a > b ? a : b) + 1;
}
static rb *rotr(rb *y) {
  rb *x = y->l;
  y->l = x->r;
  x->r = y;
  up(y);
  up(x);
  return x;
}
static rb *rotl(rb *x) {
  rb *y = x->r;
  x->r = y->l;
  y->l = x;
  up(x);
  up(y);
  return y;
}
static rb *ins(rb *n, const char *k) {
  if (!n) {
    n = malloc(sizeof *n + strlen(k));
    n->l = n->r = NULL;
    n->h = 1;
    strcpy(n->key, k);
    return n;
  }
  int c = strcmp(k, n->key);
  if (c < 0)
    n->l = ins(n->l, k);
  else if (c > 0)
    n->r = ins(n->r, k);
  else
    return n;
  up(n);
  int b = h(n->l) - h(n->r);
  if (b > 1) {
    if (strcmp(k, n->l->key) > 0)
      n->l = rotl(n->l);
    return rotr(n);
  }
  if (b < -1) {
    if (strcmp(k, n->r->key) < 0)
      n->r = rotr(n->r);
    return rotl(n);
  }
  return n;
}
static void walk(const rb *n, void (*f)(const char *, void *), void *ctx) {
  if (!n)
    return;
  walk(n->l, f, ctx);
  f(n->key, ctx);
  walk(n->r, f, ctx);
}
static void drop(rb *n) {
  if (n) {
    drop(n->l);
    drop(n->r);
    free(n);
  }
}
static void cat(const char *k, void *c) {
  strcat((char *)c, k);
  strcat(c, " ");
}
typedef struct {
  uint8_t *b;
  size_t len, cap;
} buf;
static void put(buf *b, const void *p, size_t n) {
  if (b->len + n > b->cap) {
    b->cap = (b->cap + n) * 2;
    b->b = realloc(b->b, b->cap);
    assert(b->b);
  }
  memcpy(b->b + b->len, p, n);
  b->len += n;
}
static void put32(buf *b, uint32_t v) {
  uint8_t t[4] = {v >> 24, v >> 16, v >> 8, v};
  put(b, t, sizeof t);
}
static uint32_t get32(const uint8_t **p) {
  uint32_t v = (uint32_t)(*p)[0] << 24 | (*p)[1] << 16 | (*p)[2] << 8 | (*p)[3];
  *p += 4;
  return v;
}
static int strcasecmp_like(const char *a, const char *b) {
  while (*a && (*a | 32) == (*b | 32))
    a++, b++;
  return (*a | 32) - (*b | 32);
}
static union {
  float f;
  uint32_t u;
} pun;
static int (*const cmps[])(const char *, const char *) = {strcmp,
                                                          strcasecmp_like};
int main(void) {
  struct list_head q;
  LIST_INIT(&q);
  struct task ts[4];
  for (int i = 0; i < 4; i++) {
    ts[i] = (struct task){.id = i, .prio = i * 5, .state = i};
    snprintf(ts[i].name, sizeof ts[i].name, "task-%02d", i);
    list_add_tail(&ts[i].node, &q);
  }
  list_del(&ts[1].node);
  struct list_head *p;
  list_for_each(p, &q) {
    struct task *t = container_of(p, struct task, node);
    printf("%s:%u:%u ", t->name, t->prio, t->state);
  }
  puts("");
  rb *r = NULL;
  char words[] = "the quick brown fox jumps over the lazy dog";
  for (char *s = NULL, *w = strtok_r(words, " ", &s); w;
       w = strtok_r(NULL, " ", &s))
    r = ins(r, w);
  char o[64] = "";
  walk(r, cat, o);
  printf("%s%d\n", o, r->h);
  drop(r);
  buf b = {0};
  put32(&b, 0xDEADBEEF);
  put32(&b, 42);
  put(&b, "hi", 3);
  const uint8_t *c = b.b;
  uint32_t a1 = get32(&c), a2 = get32(&c);
  printf("%08x %u %s %zu\n", a1, a2, (const char *)c, b.len);
  free(b.b);
  pun.f = 1.5f;
  printf("%#x %d\n", pun.u, cmps[0]("a", "a") + cmps[1]("A", "a"));
  static int memo[20];
  int fibn = 0;
  for (int i = 0; i < 20; i++)
    fibn = memo[i] = i < 2 ? i : memo[i - 1] + memo[i - 2];
  printf("%d\n", fibn);
  goto end;
end:;
  int m[2][3] = {{1, 2, 3}, {4}};
  int (*row)[3] = m;
  printf("%d %d %zu\n", row[1][0], (*(m + 0))[2], sizeof m / sizeof *m);
  return 0;
}
