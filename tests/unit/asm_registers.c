// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Assembly that accesses no other memory than its operands, which both models
// translate, and the functions of <cpuid.h>.

#include <cpuid.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static uint64_t mulhi(uint64_t a, uint64_t b, uint64_t *lo) {
  uint64_t hi;
  __asm__("mulq %3" : "=a"(*lo), "=d"(hi) : "%0"(a), "rm"(b) : "cc");
  return hi;
}
static void cpuid(uint32_t leaf, uint32_t *a, uint32_t *b, uint32_t *c,
                  uint32_t *d) {
  __asm__ volatile("cpuid"
                   : "=a"(*a), "=b"(*b), "=c"(*c), "=d"(*d)
                   : "a"(leaf), "c"(0));
}
static uint32_t rol(uint32_t x, uint8_t n) {
  __asm__("roll %b1, %0" : "+r"(x) : "c"(n) : "cc");
  return x;
}
static int cas(int *p, int old, int neu) {
  unsigned char ok;
  __asm__ volatile("lock; cmpxchgl %3, %1\n\tsete %0"
                   : "=q"(ok), "+m"(*p), "+a"(old)
                   : "r"(neu)
                   : "memory", "cc");
  return ok;
}
static int cmp(int a, int b) {
  int lt;
  __asm__("cmpl %2, %1" : "=@ccl"(lt) : "r"(a), "r"(b));
  return lt;
}
static double root(double x) {
  double r;
  __asm__("sqrtsd %1, %0" : "=x"(r) : "x"(x));
  return r;
}
static int loop(int n) {
  int s = 0;
  __asm__("1:\n\taddl %[n], %[s]\n\tdecl %[n]\n\tjnz 1b"
          : [s] "+r"(s), [n] "+r"(n)
          :
          : "cc");
  return s;
}
static uint16_t swap16(uint16_t x) {
  __asm__("xchgb %h0, %b0" : "+Q"(x));
  return x;
}
static void add128(uint64_t *r, const uint64_t *a) {
  __asm__("addq %2, %0\n\tadcq %3, %1"
          : "+r"(r[0]), "+r"(r[1])
          : "rm"(a[0]), "m"(a[1])
          : "cc");
}
struct C {
  uint32_t v[4];
  double d;
};
int main(void) {
  uint64_t lo, hi = mulhi(0xffffffffffffffffull, 16, &lo);
  printf("%lx %lx\n", hi, lo);
  uint32_t r[4] = {0};
  cpuid(0, r, r + 1, r + 2, r + 3);
  char v[13] = {0};
  memcpy(v, &r[1], 4);
  memcpy(v + 4, &r[3], 4);
  memcpy(v + 8, &r[2], 4);
  puts(v);
  printf("%x\n", rol(0x80000001u, 4));
  int x = 5;
  printf("%d ", cas(&x, 5, 9));
  printf("%d ", x);
  printf("%d\n", cas(&x, 5, 1));
  printf("%d %d\n", cmp(1, 2), cmp(2, 1));
  printf("%g %d %x\n", root(2.25), loop(10), swap16(0x1234));
  int y = 1;
  __asm__("addl $%c1, %0\n\tsubl %2, %0" : "+m"(y) : "i"(40), "ri"(2));
  printf("%d\n", y);
  __asm__ volatile("nop");
  __asm__ volatile("pause");
  __asm__ volatile("rep; nop" ::: "memory");
  __asm__ volatile("mfence" ::: "memory");
  unsigned lo32, hi32;
  __asm__ volatile("rdtsc" : "=a"(lo32), "=d"(hi32));
  printf("%d\n", (((uint64_t)hi32 << 32) | lo32) != 0);
  uint64_t a[2] = {~0ull, 1}, b[2] = {2, 3};
  add128(a, b);
  printf("%lu %lu\n", a[0], a[1]);
  struct C c = {{1, 2, 3, 4}, 4.0};
  __asm__("bswap %0" : "=r"(c.v[2]) : "0"(c.v[1]));
  __asm__("sqrtsd %1, %0" : "=x"(c.d) : "m"(c.d));
  printf("%x %g\n", c.v[2], c.d);
  uint32_t ebx;
  __asm__ volatile("pushq %%rbx\n\tcpuid\n\tmovl %%ebx, %%esi\n\tpopq %%rbx"
                   : "=S"(ebx)
                   : "a"(0), "c"(0)
                   : "rdx", "cc");
  printf("%d\n", ebx == r[1]);
  uint32_t a2, b2, c2, d2;
  __asm__ volatile("xchgq %%rbx, %q1\n\tcpuid\n\txchgq %%rbx, %q1"
                   : "=a"(a2), "=r"(b2), "=c"(c2), "=d"(d2)
                   : "0"(0), "2"(0));
  printf("%d\n", b2 == r[1]);
  __asm__ volatile("mov %%rbx, %%rsi\n\tcpuid\n\txchg %%rbx, %%rsi"
                   : "=a"(a2), "=S"(b2), "=c"(c2), "=d"(d2)
                   : "0"(0), "2"(0));
  printf("%d\n", b2 == r[1]);
  long l;
  __asm__("leaq 4(%1,%1,2), %0" : "=r"(l) : "r"(10L));
  printf("%ld\n", l);
  unsigned short cw;
  __asm__("fnstcw %0" : "=m"(cw));
  printf("%x\n", cw);
  unsigned e0, e1, e2, e3;
  if (__get_cpuid(1, &e0, &e1, &e2, &e3))
    printf("%d %d\n", !!(e2 & bit_SSE4_2), !!(e3 & bit_SSE2));
  if (__get_cpuid_count(7, 0, &e0, &e1, &e2, &e3))
    printf("%d\n", !!(e1 & bit_AVX2));
  printf("%d\n", __get_cpuid_max(0, 0) == r[0]);
}
