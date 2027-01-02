// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Compression, a hash function, expressions, a puzzle and a cellular automaton.

#define _GNU_SOURCE
#include <ctype.h>
#include <float.h>
#include <limits.h>
#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
/* inflate-like bit reader, LZ77, sha256, expression evaluator, matrix, sudoku,
 * game of life, calendar */
typedef struct {
  const uint8_t *p, *end;
  uint64_t bits;
  int n;
} Br;
static uint32_t get(Br *b, int n) {
  while (b->n < n) {
    b->bits |= (uint64_t)(b->p < b->end ? *b->p++ : 0) << b->n;
    b->n += 8;
  }
  uint32_t r = b->bits & ((1ull << n) - 1);
  b->bits >>= n;
  b->n -= n;
  return r;
}
typedef struct {
  uint8_t *p;
  size_t n;
  uint64_t acc;
  int k;
} Bw;
static void put(Bw *b, uint32_t v, int n) {
  b->acc |= (uint64_t)v << b->k;
  b->k += n;
  while (b->k >= 8) {
    b->p[b->n++] = (uint8_t)b->acc;
    b->acc >>= 8;
    b->k -= 8;
  }
}
static size_t lz(const uint8_t *s, size_t n, uint8_t *o) {
  Bw w = {o, 0, 0, 0};
  static int head[1 << 12];
  memset(head, 0xff, sizeof head);
  for (size_t i = 0; i < n;) {
    int best = 0, d = 0;
    if (i + 3 <= n) {
      unsigned h =
          ((s[i] << 16 | s[i + 1] << 8 | s[i + 2]) * 2654435761u) >> 20;
      int j = head[h];
      head[h] = (int)i;
      if (j >= 0 && i - j < 4096) {
        while (best < 18 && i + best < n && s[j + best] == s[i + best])
          best++;
        d = (int)(i - j);
      }
    }
    if (best >= 3) {
      put(&w, 1, 1);
      put(&w, d, 12);
      put(&w, best - 3, 4);
      i += best;
    } else {
      put(&w, 0, 1);
      put(&w, s[i++], 8);
    }
  }
  put(&w, 0, 7);
  return w.n;
}
static void unlz(const uint8_t *s, size_t n, uint8_t *o, size_t m) {
  Br b = {s, s + n, 0, 0};
  uint8_t *q = o;
  while (q < o + m)
    if (get(&b, 1)) {
      int d = get(&b, 12), l = get(&b, 4) + 3;
      while (l--)
        *q = q[-d], q++;
    } else
      *q++ = get(&b, 8);
}
#define ROR(x, n) ((x) >> (n) | (x) << (32 - (n)))
static void sha256(const void *data, size_t len, uint8_t out[32]) {
  static uint32_t K[64], H0[8];
  if (!K[0]) {
    int n = 0;
    for (int p = 2; n < 64; p++) {
      bool prime = true;
      for (int q = 2; q * q <= p; q++)
        if (p % q == 0) {
          prime = false;
          break;
        }
      if (!prime)
        continue;
      double c = cbrt(p), r = sqrt(p);
      if (n < 8)
        H0[n] = (uint32_t)((r - floor(r)) * 4294967296.0);
      K[n++] = (uint32_t)((c - floor(c)) * 4294967296.0);
    }
  }
  uint32_t h[8];
  memcpy(h, H0, sizeof h);
  size_t tot = (len + 9 + 63) / 64 * 64;
  uint8_t *m = calloc(tot, 1);
  memcpy(m, data, len);
  m[len] = 0x80;
  for (int i = 0; i < 8; i++)
    m[tot - 1 - i] = (uint8_t)((uint64_t)len * 8 >> 8 * i);
  for (size_t o = 0; o < tot; o += 64) {
    uint32_t w[64];
    for (int i = 0; i < 16; i++)
      w[i] = (uint32_t)m[o + 4 * i] << 24 | m[o + 4 * i + 1] << 16 |
             m[o + 4 * i + 2] << 8 | m[o + 4 * i + 3];
    for (int i = 16; i < 64; i++)
      w[i] = w[i - 16] +
             (ROR(w[i - 15], 7) ^ ROR(w[i - 15], 18) ^ w[i - 15] >> 3) +
             w[i - 7] +
             (ROR(w[i - 2], 17) ^ ROR(w[i - 2], 19) ^ w[i - 2] >> 10);
    uint32_t v[8];
    memcpy(v, h, sizeof v);
    for (int i = 0; i < 64; i++) {
      uint32_t t1 = v[7] + (ROR(v[4], 6) ^ ROR(v[4], 11) ^ ROR(v[4], 25)) +
                    ((v[4] & v[5]) ^ (~v[4] & v[6])) + K[i] + w[i],
               t2 = (ROR(v[0], 2) ^ ROR(v[0], 13) ^ ROR(v[0], 22)) +
                    ((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
      memmove(v + 1, v, 7 * sizeof *v);
      v[4] += t1;
      v[0] = t1 + t2;
    }
    for (int i = 0; i < 8; i++)
      h[i] += v[i];
  }
  free(m);
  for (int i = 0; i < 32; i++)
    out[i] = h[i / 4] >> (24 - 8 * (i % 4));
}
static const char *ep;
static double expr(void);
static double atom(void) {
  while (isspace((unsigned char)*ep))
    ep++;
  if (*ep == '(') {
    ep++;
    double v = expr();
    if (*ep == ')')
      ep++;
    return v;
  }
  if (*ep == '-')
    return ep++, -atom();
  char *e;
  double v = strtod(ep, &e);
  if (e == ep) {
    double (*f)(double) = NULL;
    if (!strncmp(ep, "sin", 3))
      f = sin;
    else if (!strncmp(ep, "sqrt", 4))
      f = sqrt, ep++;
    ep += 3;
    return f ? f(atom()) : NAN;
  }
  ep = e;
  return v;
}
static double pw(void) {
  double a = atom();
  while (*ep == ' ')
    ep++;
  return *ep == '^' ? ep++, pow(a, pw()) : a;
}
static double term(void) {
  double a = pw();
  for (;;) {
    while (*ep == ' ')
      ep++;
    if (*ep == '*')
      ep++, a *= pw();
    else if (*ep == '/')
      ep++, a /= pw();
    else
      return a;
  }
}
static double expr(void) {
  double a = term();
  for (;;)
    switch (*ep) {
    case '+':
      ep++;
      a += term();
      break;
    case '-':
      ep++;
      a -= term();
      break;
    case ' ':
      ep++;
      break;
    default:
      return a;
    }
}
static int sud[9][9];
static bool ok(int r, int c, int v) {
  for (int i = 0; i < 9; i++)
    if (sud[r][i] == v || sud[i][c] == v ||
        sud[r / 3 * 3 + i / 3][c / 3 * 3 + i % 3] == v)
      return false;
  return true;
}
static bool solve(int p) {
  if (p == 81)
    return true;
  int *x = &sud[p / 9][p % 9];
  if (*x)
    return solve(p + 1);
  for (int v = 1; v <= 9; v++)
    if (ok(p / 9, p % 9, v)) {
      *x = v;
      if (solve(p + 1))
        return true;
      *x = 0;
    }
  return false;
}
typedef unsigned char Grid[16][16];
static void life(Grid g) {
  Grid n;
  for (int y = 0; y < 16; y++)
    for (int x = 0; x < 16; x++) {
      int c = 0;
      for (int d = 0; d < 9; d++)
        if (d != 4)
          c += g[(y + d / 3 + 15) % 16][(x + d % 3 + 15) % 16];
      n[y][x] = c == 3 || (c == 2 && g[y][x]);
    }
  memcpy(g, n, sizeof n);
}
int main(void) {
  const char *txt =
      "the rain in spain falls mainly on the plain; the rain in spain stays.";
  size_t n = strlen(txt) + 1;
  uint8_t z[256], back[256];
  size_t k = lz((const uint8_t *)txt, n, z);
  unlz(z, k, back, n);
  printf("%zu %zu %d\n", n, k, strcmp(txt, (char *)back));
  uint8_t d[32];
  sha256("abc", 3, d);
  for (int i = 0; i < 32; i++)
    printf("%02x", d[i]);
  puts("");
  const char *es[] = {"1+2*3", "(1+2)*-3", "2^3^2", "sqrt(16)/ 4 + sin(0)",
                      "10 - 4 - 3"};
  for (size_t i = 0; i < sizeof es / sizeof *es; i++) {
    ep = es[i];
    printf("%s = %g%s", es[i], expr(),
           i + 1 < sizeof es / sizeof *es ? "; " : "\n");
  }
  const char *p = "530070000600195000098000060800060003400803001700020006060000"
                  "280000419005000080079";
  for (int i = 0; i < 81; i++)
    sud[i / 9][i % 9] = p[i] - '0';
  printf("%d ", solve(0));
  for (int i = 0; i < 9; i++)
    printf("%d", sud[8][i]);
  puts("");
  Grid g = {[1][2] = 1, [2][3] = 1, [3] = {0, 1, 1, 1}};
  for (int i = 0; i < 64; i++)
    life(g);
  int live = 0;
  for (int i = 0; i < 256; i++)
    live += g[i / 16][i % 16];
  printf("%d %d\n", live, g[1][2]);
  struct tm t = {.tm_year = 124, .tm_mon = 1, .tm_mday = 30};
  time_t tt = timegm(&t);
  char b[64];
  strftime(b, sizeof b, "%Y-%m-%d %A %j", gmtime(&tt));
  puts(b);
  int (*mat)[3] = malloc(3 * sizeof *mat);
  for (int i = 0; i < 9; i++)
    mat[i / 3][i % 3] = i * i;
  int tr = 0;
  for (int i = 0; i < 3; i++)
    tr += mat[i][i];
  printf("%d %g %.3e %a\n", tr, DBL_EPSILON, 12345.678, 0.5);
  free(mat);
  return 0;
}
