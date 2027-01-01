// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structs in memory from an allocator that only knows bytes, whose fields are
// accessed one by one.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct inner {
  short a;
  char tag[3];
};
struct state {
  int id;
  unsigned flag : 3, rest : 29;
  unsigned char codes[6][258];
  unsigned short cube[2][3][4];
  struct inner grid[2][2];
  struct inner one;
  struct state *next;
  int (*fn)(struct state *, int);
  double big[500];
};
typedef void *(*alloc_fn)(void *opaque, size_t n, size_t size);
static void *zalloc(void *opaque, size_t n, size_t size) {
  (void)opaque;
  return calloc(n, size);
}
static int add(struct state *s, int x) { return s->id + x; }
static int total(const unsigned char *p, int n) {
  int t = 0;
  while (n--)
    t += *p++;
  return t;
}
static void fill(unsigned char *row, int v, int n) {
  for (int i = 0; i < n; ++i)
    row[i] = v;
}
int main(void) {
  alloc_fn alloc = zalloc;
  struct state *s = alloc(NULL, 1, sizeof(struct state));
  s->id = 4;
  s->flag = 5;
  s->rest = 1000;
  s->fn = add;
  s->next = s;
  for (int t = 0; t < 6; ++t)
    for (int v = 0; v < 258; ++v)
      s->codes[t][v] = (unsigned char)(t * v);
  s->cube[1][2][3] = 77;
  s->cube[1][2][3]++;
  s->cube[0][1][2] += 5;
  s->grid[1][0].a = -3;
  s->grid[1][0].tag[2] = 'z';
  s->one = s->grid[1][0];
  s->one.a *= 2;
  for (int i = 0; i < 500; ++i)
    s->big[i] = i * 0.5;
  fill(s->codes[2], 1, 258);
  fill(&s->codes[3][250], 9, 8);
  memset(&s->cube[0][0], 0, sizeof s->cube[0][0] * 4);
  printf("%d %u %u %d\n", s->next->id, s->flag, s->rest, s->fn(s, 3));
  printf("%d %d %d %d\n", total(s->codes[2], 258), total(s->codes[3], 258),
         s->codes[5][51], s->next->next->codes[4][4]);
  printf("%d %d %d\n", s->cube[1][2][3], s->cube[0][1][2], s->cube[1][0][0]);
  printf("%d %c %d %c\n", s->grid[1][0].a, s->grid[1][0].tag[2], s->one.a,
         s->one.tag[2]);
  unsigned short (*plane)[4] = s->cube[1];
  printf("%d\n", plane[2][3]);
  double sum = 0;
  for (int i = 0; i < 500; ++i)
    sum += s->big[i];
  printf("%g\n", sum);
  FILE **slot = malloc(sizeof *slot * 2);
  slot[1] = stdout;
  fprintf(slot[1], "stream\n");
  free(slot);
  free(s);
  return 0;
}
