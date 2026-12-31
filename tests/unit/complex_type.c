// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=gnu17
#include <complex.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
typedef double complex cd;
struct pole {
  cd at;
  float complex gain;
  int order;
};
static const cd unit = 0.5 + 2 * I;
static cd table[3] = {1, I, 2 - I};
static void show(cd z) { printf("(%g,%g) ", creal(z), cimag(z)); }
static void showf(float complex z) { printf("(%g,%g) ", crealf(z), cimagf(z)); }
static void fft(cd *a, int n, int inverse) {
  for (int i = 1, j = 0; i < n; ++i) {
    int bit = n >> 1;
    for (; j & bit; bit >>= 1)
      j ^= bit;
    j ^= bit;
    if (i < j) {
      cd t = a[i];
      a[i] = a[j];
      a[j] = t;
    }
  }
  for (int len = 2; len <= n; len <<= 1) {
    cd wlen = cexp(I * (2 * M_PI / len * (inverse ? -1 : 1)));
    for (int i = 0; i < n; i += len) {
      cd w = 1;
      for (int k = 0; k < len / 2; ++k) {
        cd u = a[i + k], v = a[i + k + len / 2] * w;
        a[i + k] = u + v;
        a[i + k + len / 2] = u - v;
        w *= wlen;
      }
    }
  }
  if (inverse)
    for (int i = 0; i < n; ++i)
      a[i] /= n;
}
static cd apply(cd (*f)(cd), cd z) { return f(z); }
static cd square(cd z) { return z * z; }
int main(void) {
  show(unit);
  show(table[1]);
  show(table[1] * table[2]);
  show(unit / table[2]);
  puts("");
  cd *heap = malloc(8 * sizeof *heap);
  for (int i = 0; i < 8; ++i)
    heap[i] = i % 3;
  fft(heap, 8, 0);
  for (int i = 0; i < 8; ++i)
    printf("%.6f %.6f\n", creal(heap[i]), cimag(heap[i]));
  fft(heap, 8, 1);
  for (int i = 0; i < 8; ++i)
    printf("%d ", (int)lround(creal(heap[i])));
  puts("");
  double *parts = (double *)heap;
  parts[1] = 42;
  show(heap[0]);
  puts("");
  free(heap);
  struct pole p = {1 + I, 2.5f, 3};
  p.at += 2;
  p.at *= p.gain;
  p.gain -= I;
  p.gain /= 2.0;
  show(p.at);
  showf(p.gain);
  printf("%d\n", p.order);
  cd z = 3 - 4 * I;
  double *im = &__imag__ z;
  *im += 1;
  __real__ z *= 2;
  show(z);
  show(-z);
  show(~z);
  show(conj(z));
  puts("");
  printf("%d %d %d %d\n", z == 6 - 3 * I, z != 6, !z, z ? 1 : 0);
  double r = z;
  int n = z;
  _Bool b = 0 * I;
  float complex narrow = z;
  printf("%g %d %d %zu %zu\n", r, n, b, sizeof(float complex),
         _Alignof(double complex));
  showf(narrow * 2);
  show(5 / z);
  show(2 - z);
  show(z + 1.5f);
  puts("");
  show(csqrt(-1));
  show(cpow(I, 2));
  show(clog(z));
  show(cproj(INFINITY + 0 * I));
  showf(csinf(1));
  puts("");
  printf("%.10g %.10g %.10g\n", cabs(3 + 4 * I), carg(-1), cabsf(narrow));
  show(apply(square, 1 + I));
  show(apply(csqrt, 2 * I));
  puts("");
  show(__builtin_complex(0.0, -0.0));
  show((INFINITY * I) * (1 + I));
  show((1 + I) / 0.0);
  puts("");
  long double complex l = 1.5L + 2.5iL;
  printf("%Lg %Lg\n", creall(l), cimagl(l));
  cd c = {1, 2}, d = {7};
  show(c);
  show(d);
  show((cd){3, 4});
  show(c++);
  show(--c);
  puts("");
  return 0;
}
