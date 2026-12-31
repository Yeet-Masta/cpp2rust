// translation-fail: refcount
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The constraints, registers and clobbers of x86-64 assembly.

#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>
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
static long sys_write(int fd, const void *buf, size_t n) {
  long ret;
  register long rdi __asm__("rdi") = fd;
  __asm__ volatile("syscall"
                   : "=a"(ret)
                   : "0"((long)SYS_write), "r"(rdi), "S"(buf), "d"(n)
                   : "rcx", "r11", "memory");
  return ret;
}
static size_t my_strlen(const char *s) {
  size_t n;
  __asm__("repne scasb\n\tnotq %0\n\tdecq %0"
          : "=c"(n), "+D"(s)
          : "a"(0), "0"(-1L)
          : "cc", "memory");
  return n;
}
static void copy(void *d, const void *s, size_t n) {
  __asm__ volatile("rep movsb" : "+D"(d), "+S"(s), "+c"(n) : : "memory");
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
__asm__(".text\n.globl twice_asm\n.type twice_asm, "
        "@function\ntwice_asm:\n\tleal (%rdi,%rdi), %eax\n\tret\n");
int twice_asm(int);
int main(void) {
  uint64_t lo, hi = mulhi(0xffffffffffffffffull, 16, &lo);
  printf("%lx %lx\n", hi, lo);
  uint32_t r[4] = {0};
  cpuid(0, r, r + 1, r + 2, r + 3);
  char v[13] = {0};
  memcpy(v, &r[1], 4);
  memcpy(v + 4, &r[3], 4);
  memcpy(v + 8, &r[2], 4);
  printf("%zu %d\n", strlen(v), r[0] > 0);
  printf("%x\n", rol(0x80000001u, 4));
  int x = 5;
  printf("%d %d %d\n", cas(&x, 5, 9), x, cas(&x, 5, 1));
  fflush(stdout);
  printf("%ld\n", sys_write(1, "raw\n", 4));
  printf("%zu\n", my_strlen("hello"));
  char b[6];
  copy(b, "world", 6);
  puts(b);
  printf("%d %d\n", cmp(1, 2), cmp(2, 1));
  printf("%g %d %x\n", root(2.25), loop(10), swap16(0x1234));
  printf("%d\n", twice_asm(21));
  int y = 1;
  __asm__("addl $%c1, %0\n\tsubl %2, %0" : "+m"(y) : "i"(40), "ri"(2));
  printf("%d\n", y);
  __asm__ volatile("nop");
  __asm__ volatile("" : : : "memory");
  int arr[3] = {1, 2, 3}, out;
  __asm__("movl 4%1, %0" : "=r"(out) : "m"(arr[0]));
  printf("%d\n", out);
  unsigned lo32, hi32;
  __asm__ volatile("rdtsc" : "=a"(lo32), "=d"(hi32));
  printf("%d\n", (((uint64_t)hi32 << 32) | lo32) != 0);
  return 0;
}
