// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects that grow in an obstack.
#define _GNU_SOURCE
#include <obstack.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define obstack_chunk_alloc malloc
#define obstack_chunk_free free
struct node {
  int v;
  struct node *next;
};
static int allocated;
static void *take(void *arg, size_t n) {
  ++*(int *)arg;
  return malloc(n);
}
static void give(void *arg, void *p) {
  --*(int *)arg;
  free(p);
}
int main(void) {
  struct obstack o;
  obstack_init(&o);
  char *a = obstack_copy0(&o, "hello", 5);
  char *b = obstack_copy(&o, "world", 6);
  printf("%s %s %d\n", a, b, (int)(b - a));
  for (int i = 0; i < 3000; ++i)
    obstack_1grow(&o, 'a' + i % 26);
  obstack_grow(&o, "!", 1);
  obstack_1grow(&o, 0);
  printf("%d ", obstack_object_size(&o));
  char *big = obstack_finish(&o);
  printf("%zu %c\n", strlen(big), big[2999]);
  struct node *list = NULL;
  for (int i = 0; i < 500; ++i) {
    struct node *n = obstack_alloc(&o, sizeof *n);
    n->v = i;
    n->next = list;
    list = n;
  }
  int sum = 0;
  for (struct node *n = list; n; n = n->next)
    sum += n->v;
  printf("%d %d\n", sum, obstack_memory_used(&o));
  for (int i = 0; i < 2000; ++i)
    obstack_int_grow(&o, i);
  int *numbers = obstack_finish(&o);
  printf("%d %d %d\n", numbers[0], numbers[1999], (int)obstack_room(&o) % 16);
  obstack_ptr_grow(&o, a);
  obstack_ptr_grow(&o, NULL);
  char **strings = obstack_finish(&o);
  printf("%s %d\n", strings[0], strings[1] == NULL);
  obstack_printf(&o, "%d-%s", 42, "x");
  obstack_1grow(&o, 0);
  printf("%s\n", (char *)obstack_finish(&o));
  obstack_blank(&o, 10);
  memset(obstack_base(&o), 'z', 10);
  obstack_blank(&o, -4);
  obstack_1grow(&o, 0);
  printf("%s\n", (char *)obstack_finish(&o));
  obstack_free(&o, b);
  char *c = obstack_copy0(&o, "again", 5);
  printf("%d %s %s\n", c == b, a, c);
  printf("%d\n", obstack_empty_p(&o));
  obstack_free(&o, NULL);
  struct obstack p;
  obstack_specify_allocation_with_arg(&p, 128, 8, take, give, &allocated);
  printf("%d %d\n", (int)obstack_chunk_size(&p), obstack_alignment_mask(&p));
  for (int i = 0; i < 50; ++i)
    obstack_alloc(&p, 30);
  printf("%d\n", allocated);
  obstack_free(&p, NULL);
  printf("%d\n", allocated);
}
