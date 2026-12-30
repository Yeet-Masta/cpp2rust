// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stddef.h>

#if defined(__linux__)
#include <byteswap.h>
#elif !defined(__APPLE__)
#error "Unsupported platform"
#endif

long f1(long exp, long c) { return __builtin_expect(exp, c); }
int f2(unsigned int x) { return __builtin_ctz(x); }
int f3(unsigned int x) { return __builtin_clz(x); }
#if defined(__linux__)
unsigned short f4(unsigned short x) { return bswap_16(x); }
unsigned int f5(unsigned int x) { return bswap_32(x); }
unsigned long long f6(unsigned long long x) { return bswap_64(x); }
#elif defined(__APPLE__)
unsigned short f4(unsigned short x) { return __builtin_bswap16(x); }
unsigned int f5(unsigned int x) { return __builtin_bswap32(x); }
unsigned long long f6(unsigned long long x) { return __builtin_bswap64(x); }
#endif
int f7(unsigned long x) { return __builtin_ctzl(x); }
int f8(unsigned long x) { return __builtin_popcountl(x); }
int f12(long a, long b, long *r) { return __builtin_mul_overflow(a, b, r); }
int f13(long long a, long long b, long long *r) {
  return __builtin_mul_overflow(a, b, r);
}
#if defined(__x86_64__) || defined(__i386__)
void f11(void) { return __builtin_ia32_pause(); }
#endif

void *f14(void *dst, const void *src, __SIZE_TYPE__ n) {
  return __builtin_memcpy(dst, src, n);
}

void f15(void) { return __builtin_abort(); }

int f16(unsigned long x) { return __builtin_clzl(x); }

float f17(void) { return __builtin_inff(); }

float f18(const char *tagp) { return __builtin_nanf(tagp); }

int f19(unsigned int x) { return __builtin_popcount(x); }

int f20(unsigned int x) { return __builtin_parity(x); }

int f21(unsigned long x) { return __builtin_parityl(x); }

int f22(unsigned long long x) { return __builtin_popcountll(x); }

int f23(unsigned long long x) { return __builtin_ctzll(x); }

int f24(unsigned long long x) { return __builtin_clzll(x); }

int f25(unsigned long long x) { return __builtin_parityll(x); }

int f26(int x) { return __builtin_ffs(x); }

int f27(long x) { return __builtin_ffsl(x); }

int f28(long long x) { return __builtin_ffsll(x); }

int f29(float x) { return __builtin_isnan(x); }

int f30(float x) { return __builtin_isinf(x); }

int f31(float x) { return __builtin_isfinite(x); }

int f32(float x) { return __builtin_isnormal(x); }

int f33(float x) { return __builtin_signbit(x); }

int f34(float x) { return __builtin_isinf_sign(x); }

int f35(int a, int b, int c, int d, int e, float x) {
  return __builtin_fpclassify(a, b, c, d, e, x);
}

int f36(float x, float y) { return __builtin_isgreater(x, y); }

int f37(float x, float y) { return __builtin_isgreaterequal(x, y); }

int f38(float x, float y) { return __builtin_isless(x, y); }

int f39(float x, float y) { return __builtin_islessequal(x, y); }

int f40(float x, float y) { return __builtin_islessgreater(x, y); }

int f41(float x, float y) { return __builtin_isunordered(x, y); }

int f42(double x) { return __builtin_isnan(x); }

int f43(double x) { return __builtin_isinf(x); }

int f44(double x) { return __builtin_isfinite(x); }

int f45(double x) { return __builtin_isnormal(x); }

int f46(double x) { return __builtin_signbit(x); }

int f47(double x) { return __builtin_isinf_sign(x); }

int f48(int a, int b, int c, int d, int e, double x) {
  return __builtin_fpclassify(a, b, c, d, e, x);
}

int f49(double x, double y) { return __builtin_isgreater(x, y); }

int f50(double x, double y) { return __builtin_isgreaterequal(x, y); }

int f51(double x, double y) { return __builtin_isless(x, y); }

int f52(double x, double y) { return __builtin_islessequal(x, y); }

int f53(double x, double y) { return __builtin_islessgreater(x, y); }

int f54(double x, double y) { return __builtin_isunordered(x, y); }

int f55(long double x) { return __builtin_isnan(x); }

int f56(long double x) { return __builtin_isinf(x); }

int f57(long double x) { return __builtin_isfinite(x); }

int f58(long double x) { return __builtin_isnormal(x); }

int f59(long double x) { return __builtin_signbit(x); }

int f60(long double x) { return __builtin_isinf_sign(x); }

int f61(int a, int b, int c, int d, int e, long double x) {
  return __builtin_fpclassify(a, b, c, d, e, x);
}

int f62(long double x, long double y) { return __builtin_isgreater(x, y); }

int f63(long double x, long double y) { return __builtin_isgreaterequal(x, y); }

int f64(long double x, long double y) { return __builtin_isless(x, y); }

int f65(long double x, long double y) { return __builtin_islessequal(x, y); }

int f66(long double x, long double y) { return __builtin_islessgreater(x, y); }

int f67(long double x, long double y) { return __builtin_isunordered(x, y); }

int f68(const void *a, const void *b, __SIZE_TYPE__ n) {
  return __builtin_memcmp(a, b, n);
}
