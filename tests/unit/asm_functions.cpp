// translation-fail: refcount
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Assembly in templates and classes, and functions that it defines.

#include <atomic>
#include <cstdint>
#include <cstdio>
template <class T> T bswap(T x) {
  __asm__("bswap %0" : "+r"(x));
  return x;
}
struct Spin {
  volatile int v = 0;
  void lock() {
    int one = 1;
    do {
      one = 1;
      __asm__ volatile("xchgl %0, %1" : "+r"(one), "+m"(v) : : "memory");
    } while (one);
  }
  void unlock() { __asm__ volatile("movl $0, %0" : "=m"(v) : : "memory"); }
};
struct Out {
  uint32_t eax, ebx, ecx, edx;
};
static Out cpuid(uint32_t l) {
  Out o;
  asm volatile("pushq %%rbx\n\tcpuid\n\tmovl %%ebx, %%esi\n\tpopq %%rbx"
               : "=a"(o.eax), "=S"(o.ebx), "=c"(o.ecx), "=d"(o.edx)
               : "a"(l), "c"(0));
  return o;
}
static unsigned long addc(unsigned long *r, const unsigned long *a,
                          const unsigned long *b, long n) {
  unsigned long c = 0;
  for (long i = 0; i < n; ++i) {
    asm("addq $-1, %[c]\n\tmovq (%[a],%[i],8), %%r8\n\tadcq (%[b],%[i],8), "
        "%%r8\n\tmovq %%r8, (%[r],%[i],8)\n\tsetc %b[c]\n\tmovzbl %b[c], %k[c]"
        : [c] "+&r"(c)
        : [a] "r"(a), [b] "r"(b), [r] "r"(r), [i] "r"(i)
        : "r8", "cc", "memory");
  }
  return c;
}
int withbx(int a, int *p, bool &z) {
  int r;
  asm("addl %2, %%ebx\n\taddl %3, %%ebx"
      : "=b"(r), "=@ccz"(z)
      : "r"(a), "m"(*p), "0"(10));
  return r;
}
int clob(int a) {
  int r;
  asm("movl %1, %%ebx\n\tleal 1(%%rbx), %0" : "=r"(r) : "r"(a) : "rbx");
  return r;
}
bool parity(unsigned char c) {
  bool p;
  asm("testb %1, %1\n\tsetnp %0" : "=q"(p) : "q"(c) : "cc");
  return p;
}
extern "C" long sum3(long, const int *, double);
long over(int);
asm(".globl sum3\nsum3:\n\tmovslq (%rsi), %rax\n\taddq %rdi, %rax\n\tcvttsd2si "
    "%xmm0, %rdi\n\taddq %rdi, %rax\n\tret\n.globl "
    "_Z4overi\n_Z4overi:\n\tmovslq %edi, %rax\n\tnegq %rax\n\tret");
int main() {
  std::printf("%x %lx\n", bswap(0x11223344u), bswap(0x1122334455667788ul));
  Spin s;
  s.lock();
  std::printf("%d ", s.v);
  s.unlock();
  std::printf("%d\n", s.v);
  std::printf("%d\n", cpuid(0).ebx != 0);
  unsigned long a[2] = {~0ul, 1}, b[2] = {1, 2}, r[2];
  std::printf("%lu ", addc(r, a, b, 2));
  std::printf("%lu %lu\n", r[0], r[1]);
  int q = -15;
  bool z;
  int w = withbx(5, &q, z);
  std::printf("%d %d %d\n", w, z, clob(8));
  std::printf("%d%d\n", parity(3), parity(1));
  int i = 5;
  std::printf("%ld %ld\n", sum3(1, &i, 3.7), over(9));
  float f = 1.5f, g = 2;
  asm("mulss %1, %0" : "+x"(f) : "x"(g));
  std::printf("%g\n", f);
  enum E { A, B = 7 } e = B;
  int ei;
  asm("movl %1, %0" : "=r"(ei) : "r"(e));
  std::printf("%d {%d}\n", ei, 0);
  return 0;
}
