// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
typedef struct {
  double d;
  int a[9];
} big;
static size_t f(void) {
  typedef struct {
    char c;
    int t;
  } t_a;
  return sizeof(t_a) - sizeof(int);
}
static size_t g(void) {
  typedef struct {
    char c;
    big t;
  } t_a;
  return sizeof(t_a) - sizeof(big);
}
static int h(void) {
  struct local {
    int x;
  } v = {3};
  enum kind { A = 4 } k = A;
  return v.x + k;
}
static int i(void) {
  struct local {
    char y[3];
    short z;
  } v = {{1, 2, 3}, 9};
  enum kind { A = 8 } k = A;
  union u {
    int a;
    char b;
  } w = {5};
  return v.z + v.y[2] + k + w.a;
}
static int j(void) {
  union u {
    long a;
    short b[4];
  } w = {7};
  {
    struct local {
      int q;
    } v = {1};
    w.a += v.q;
  }
  return w.b[0];
}
static int k(void) {
  typedef enum { ONE = 1, TWO } num;
  num n = TWO;
  return n;
}
static int l(void) {
  typedef enum { ONE = 10, TWO } num;
  num n = TWO;
  return n;
}
static int m(void) {
  typedef union {
    short a;
  } box;
  box b = {2};
  return b.a + (int)sizeof b;
}
static int o(void) {
  typedef union {
    int b;
    double c;
  } box;
  box b = {3};
  return b.b + (int)sizeof b;
}
int main(void) {
  printf("%d %d %d %d\n", k(), l(), m(), o());
  printf("%zu %zu %d %d %d\n", f(), g(), h(), i(), j());
}
