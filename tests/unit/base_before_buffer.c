// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A pointer in raw memory to before a buffer, whose first index isn't 0.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct Window {
  const unsigned char *base, *next;
  unsigned limit;
};
struct Workspace {
  char *start, *used;
};
static void *reserve(struct Workspace *ws, size_t n) {
  void *p = ws->used;
  ws->used += n;
  return p;
}
static void update(struct Window *w, const unsigned char *src, size_t n) {
  size_t distance = (size_t)(w->next - w->base);
  w->limit = (unsigned)distance;
  w->base = src - distance;
  w->next = src + n;
}
int main(void) {
  struct Workspace ws;
  ws.start = ws.used = malloc(1024);
  struct Window *w = reserve(&ws, sizeof *w);
  w->base = (const unsigned char *)" ";
  w->next = w->base + 2;
  unsigned char *a = malloc(100), *b = malloc(50);
  for (int i = 0; i < 100; i++)
    a[i] = i;
  for (int i = 0; i < 50; i++)
    b[i] = 200 + i;
  update(w, a, 100);
  const unsigned char *ip = w->base + w->limit;
  printf("%d %d %d\n", ip == a, *ip, w->base[w->limit + 99]);
  update(w, b, 50);
  printf("%u %d %d %d\n", w->limit, w->base[w->limit], w->base + w->limit == b,
         w->next == b + 50);
  printf("%d\n", (int)(b + 50 - w->base));
  free(a);
  free(b);
  free(ws.start);
  return 0;
}
