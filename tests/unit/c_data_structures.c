// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// An arena, a B-tree, a virtual machine and strings in C.

#define _GNU_SOURCE
#include <assert.h>
#include <ctype.h>
#include <errno.h>
#include <inttypes.h>
#include <limits.h>
#include <setjmp.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
/* arena + string builder + generic hash + bytecode vm + b-tree */
typedef struct Chunk {
  struct Chunk *next;
  size_t used, cap;
  _Alignas(max_align_t) unsigned char data[];
} Chunk;
typedef struct {
  Chunk *head;
  size_t total;
  jmp_buf *oom;
} Arena;
static void *arena_alloc(Arena *a, size_t n) {
  n = (n + 15) & ~(size_t)15;
  if (a->total + n > 1 << 20 && a->oom)
    longjmp(*a->oom, 7);
  if (!a->head || a->head->used + n > a->head->cap) {
    size_t cap = n > 4096 ? n : 4096;
    Chunk *c = malloc(sizeof *c + cap);
    c->next = a->head;
    c->used = 0;
    c->cap = cap;
    a->head = c;
  }
  void *p = a->head->data + a->head->used;
  a->head->used += n;
  a->total += n;
  return memset(p, 0, n);
}
static void arena_free(Arena *a) {
  while (a->head) {
    Chunk *n = a->head->next;
    free(a->head);
    a->head = n;
  }
  a->total = 0;
}
#define NEW(a, T, ...)                                                         \
  ((T *)memcpy(arena_alloc(a, sizeof(T)), &(T){__VA_ARGS__}, sizeof(T)))
typedef struct {
  char *p;
  size_t n, cap;
} Sb;
__attribute__((format(printf, 2, 3))) static void sb_fmt(Sb *s, const char *f,
                                                         ...) {
  va_list ap, aq;
  va_start(ap, f);
  va_copy(aq, ap);
  int n = vsnprintf(NULL, 0, f, ap);
  va_end(ap);
  while (s->n + n + 1 > s->cap)
    s->p = realloc(s->p, s->cap = s->cap ? s->cap * 2 : 16);
  vsnprintf(s->p + s->n, n + 1, f, aq);
  va_end(aq);
  s->n += n;
}
enum { ORDER = 4 };
typedef struct Bt {
  int n;
  bool leaf;
  int key[2 * ORDER - 1];
  struct Bt *kid[2 * ORDER];
} Bt;
static void bt_split(Arena *a, Bt *x, int i) {
  Bt *y = x->kid[i], *z = arena_alloc(a, sizeof *z);
  z->leaf = y->leaf;
  z->n = ORDER - 1;
  memcpy(z->key, y->key + ORDER, (ORDER - 1) * sizeof(int));
  if (!y->leaf)
    memcpy(z->kid, &y->kid[ORDER], ORDER * sizeof *z->kid);
  y->n = ORDER - 1;
  memmove(&x->kid[i + 2], &x->kid[i + 1], (x->n - i) * sizeof *x->kid);
  x->kid[i + 1] = z;
  memmove(x->key + i + 1, x->key + i, (x->n - i) * sizeof *x->key);
  x->key[i] = y->key[ORDER - 1];
  x->n++;
}
static void bt_insert(Arena *a, Bt **root, int k) {
  Bt *r = *root;
  if (r->n == 2 * ORDER - 1) {
    Bt *s = NEW(a, Bt, .leaf = false);
    s->kid[0] = r;
    *root = s;
    bt_split(a, s, 0);
    r = s;
  }
  for (;;) {
    int i = r->n - 1;
    if (r->leaf) {
      for (; i >= 0 && k < r->key[i]; i--)
        r->key[i + 1] = r->key[i];
      r->key[i + 1] = k;
      r->n++;
      return;
    }
    while (i >= 0 && k < r->key[i])
      i--;
    i++;
    if (r->kid[i]->n == 2 * ORDER - 1) {
      bt_split(a, r, i);
      if (k > r->key[i])
        i++;
    }
    r = r->kid[i];
  }
}
static int bt_walk(const Bt *t, int (*f)(int, void *), void *ctx) {
  int c = 0;
  for (int i = 0; i <= t->n; i++) {
    if (!t->leaf)
      c += bt_walk(t->kid[i], f, ctx);
    if (i < t->n)
      c += f(t->key[i], ctx);
  }
  return c;
}
static int check_sorted(int k, void *c) {
  int *last = c;
  int ok = k >= *last;
  *last = k;
  return ok;
}
#define OPS                                                                    \
  X(PUSH)                                                                      \
  X(ADD) X(MUL) X(SUB) X(JNZ) X(DUP) X(SWAP) X(OVER) X(PRINT) X(HALT) X(ROT)
enum Op {
#define X(n) OP_##n,
  OPS
#undef X
      NOPS
};
static const char *const names[] = {
#define X(n) [OP_##n] = #n,
    OPS
#undef X
};
static int vm(const int32_t *code, Sb *out) {
  static const void *const jt[NOPS] = {
#define X(n) &&L_##n,
      OPS
#undef X
  };
  int64_t st[32], *sp = st;
  const int32_t *pc = code;
  long steps = 0;
#define NEXT                                                                   \
  do {                                                                         \
    ++steps;                                                                   \
    goto *jt[*pc++];                                                           \
  } while (0)
  NEXT;
L_PUSH:
  *sp++ = *pc++;
  NEXT;
L_ADD:
  --sp;
  sp[-1] += *sp;
  NEXT;
L_MUL:
  --sp;
  sp[-1] *= sp[0];
  NEXT;
L_SUB:
  --sp;
  sp[-1] -= sp[0];
  NEXT;
L_JNZ: {
  int32_t t = *pc++;
  if (*--sp)
    pc = code + t;
}
  NEXT;
L_DUP:
  *sp = sp[-1];
  sp++;
  NEXT;
L_SWAP: {
  int64_t t = sp[-1];
  sp[-1] = sp[-2];
  sp[-2] = t;
}
  NEXT;
L_OVER:
  *sp = sp[-2];
  ++sp;
  NEXT;
L_ROT: {
  int64_t t = sp[-3];
  sp[-3] = sp[-2];
  sp[-2] = sp[-1];
  sp[-1] = t;
}
  NEXT;
L_PRINT:
  sb_fmt(out, "%" PRId64 ";", *--sp);
  NEXT;
L_HALT:
  return (int)steps;
}
typedef struct {
  uint8_t ver : 4, ihl : 4;
  uint8_t tos;
  uint16_t len;
  union {
    uint32_t word;
    struct {
      uint8_t a, b, c, d;
    };
  } src;
} __attribute__((packed)) Hdr;
static uint16_t csum(const void *p, size_t n) {
  const uint8_t *b = p;
  uint32_t s = 0;
  for (; n > 1; n -= 2, b += 2)
    s += (uint32_t)b[0] << 8 | b[1];
  if (n)
    s += *b << 8;
  while (s >> 16)
    s = (s & 0xffff) + (s >> 16);
  return ~s;
}
static int cmpstr(const void *a, const void *b) {
  return strcmp(*(char *const *)a, *(char *const *)b);
}
static size_t split(char *s, const char *d, char **out, size_t max) {
  size_t n = 0;
  for (char *sv, *t = strtok_r(s, d, &sv); t && n < max;
       t = strtok_r(NULL, d, &sv))
    out[n++] = t;
  return n;
}
int main(void) {
  Arena a = {0};
  Bt *root = arena_alloc(&a, sizeof *root);
  root->leaf = true;
  unsigned x = 1;
  for (int i = 0; i < 2000; i++)
    bt_insert(&a, &root, (int)((x = x * 48271u % 2147483647u) % 10000));
  int last = -1;
  printf("%d %d\n", bt_walk(root, check_sorted, &last), last > 9000);
  jmp_buf jb;
  a.oom = &jb;
  volatile int got = 0;
  int r = setjmp(jb);
  if (!r)
    for (;;) {
      arena_alloc(&a, 1000);
      got++;
    }
  printf("oom %d %d\n", r, got > 500);
  arena_free(&a);
  Sb sb = {0};
  int32_t fact[] = {OP_PUSH, 1,       OP_PUSH, 10,       OP_DUP, OP_ROT,
                    OP_MUL,  OP_SWAP, OP_PUSH, 1,        OP_SUB, OP_DUP,
                    OP_JNZ,  4,       OP_SWAP, OP_PRINT, OP_HALT};
  int steps = vm(fact, &sb);
  sb_fmt(&sb, " %s/%s %05.1f|%-6s|%+d", names[OP_ROT], names[OP_HALT], 3.14159,
         "ab", 7);
  printf("%d %s\n", steps, sb.p);
  free(sb.p);
  Hdr h = {.ver = 4, .ihl = 5, .len = 0x1234, .src = {.word = 0x0100007f}};
  printf("%zu %d.%d.%d.%d %04x\n", sizeof h, h.src.a, h.src.b, h.src.c, h.src.d,
         csum(&h, sizeof h));
  char text[] = "the quick,brown fox;jumps over,the lazy dog";
  char *w[16];
  size_t n = split(text, " ,;", w, 16);
  qsort(w, n, sizeof *w, cmpstr);
  for (size_t i = 0; i < n; i++)
    if (!i || strcmp(w[i], w[i - 1]))
      printf("%s%c", w[i], i + 1 < n ? ' ' : '\n');
  char *end;
  errno = 0;
  long v = strtol("99999999999999999999", &end, 10);
  printf("%d %d %d\n", v == LONG_MAX, errno == ERANGE, *end == 0);
  char *dup = strndup("hello world", 5);
  for (char *p = dup; *p; ++p)
    *p = toupper(*p);
  puts(dup);
  free(dup);
  FILE *f = tmpfile();
  fprintf(f, "%d %s %lf\n", 5, "five", 5.5);
  rewind(f);
  int i5;
  char s5[8];
  double d5;
  printf("%d", fscanf(f, "%d %7s %lf", &i5, s5, &d5));
  printf(" %d %s %.2f\n", i5, s5, d5);
  fclose(f);
  return 0;
}
