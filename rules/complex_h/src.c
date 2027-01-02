// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifdef __cplusplus
// <complex.h> is <complex>, whose functions call the built-in functions.
#include <bits/cpp2rust_c_complex.h>
#else
#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <complex.h>
#endif

double f1(double _Complex a0) { return cabs(a0); }

float f2(float _Complex a0) { return cabsf(a0); }

long double f3(long double _Complex a0) { return cabsl(a0); }

double f4(double _Complex a0) { return carg(a0); }

float f5(float _Complex a0) { return cargf(a0); }

long double f6(long double _Complex a0) { return cargl(a0); }

double f7(double _Complex a0) { return creal(a0); }

float f8(float _Complex a0) { return crealf(a0); }

long double f9(long double _Complex a0) { return creall(a0); }

double f10(double _Complex a0) { return cimag(a0); }

float f11(float _Complex a0) { return cimagf(a0); }

long double f12(long double _Complex a0) { return cimagl(a0); }

double _Complex f13(double _Complex a0) { return cacos(a0); }

float _Complex f14(float _Complex a0) { return cacosf(a0); }

long double _Complex f15(long double _Complex a0) { return cacosl(a0); }

double _Complex f16(double _Complex a0) { return casin(a0); }

float _Complex f17(float _Complex a0) { return casinf(a0); }

long double _Complex f18(long double _Complex a0) { return casinl(a0); }

double _Complex f19(double _Complex a0) { return catan(a0); }

float _Complex f20(float _Complex a0) { return catanf(a0); }

long double _Complex f21(long double _Complex a0) { return catanl(a0); }

double _Complex f22(double _Complex a0) { return ccos(a0); }

float _Complex f23(float _Complex a0) { return ccosf(a0); }

long double _Complex f24(long double _Complex a0) { return ccosl(a0); }

double _Complex f25(double _Complex a0) { return csin(a0); }

float _Complex f26(float _Complex a0) { return csinf(a0); }

long double _Complex f27(long double _Complex a0) { return csinl(a0); }

double _Complex f28(double _Complex a0) { return ctan(a0); }

float _Complex f29(float _Complex a0) { return ctanf(a0); }

long double _Complex f30(long double _Complex a0) { return ctanl(a0); }

double _Complex f31(double _Complex a0) { return cacosh(a0); }

float _Complex f32(float _Complex a0) { return cacoshf(a0); }

long double _Complex f33(long double _Complex a0) { return cacoshl(a0); }

double _Complex f34(double _Complex a0) { return casinh(a0); }

float _Complex f35(float _Complex a0) { return casinhf(a0); }

long double _Complex f36(long double _Complex a0) { return casinhl(a0); }

double _Complex f37(double _Complex a0) { return catanh(a0); }

float _Complex f38(float _Complex a0) { return catanhf(a0); }

long double _Complex f39(long double _Complex a0) { return catanhl(a0); }

double _Complex f40(double _Complex a0) { return ccosh(a0); }

float _Complex f41(float _Complex a0) { return ccoshf(a0); }

long double _Complex f42(long double _Complex a0) { return ccoshl(a0); }

double _Complex f43(double _Complex a0) { return csinh(a0); }

float _Complex f44(float _Complex a0) { return csinhf(a0); }

long double _Complex f45(long double _Complex a0) { return csinhl(a0); }

double _Complex f46(double _Complex a0) { return ctanh(a0); }

float _Complex f47(float _Complex a0) { return ctanhf(a0); }

long double _Complex f48(long double _Complex a0) { return ctanhl(a0); }

double _Complex f49(double _Complex a0) { return cexp(a0); }

float _Complex f50(float _Complex a0) { return cexpf(a0); }

long double _Complex f51(long double _Complex a0) { return cexpl(a0); }

// Not std::clog, if the program has a using directive for std.
#ifdef __cplusplus
double _Complex f52(double _Complex a0) { return ::clog(a0); }
#else
double _Complex f52(double _Complex a0) { return clog(a0); }
#endif

float _Complex f53(float _Complex a0) { return clogf(a0); }

long double _Complex f54(long double _Complex a0) { return clogl(a0); }

double _Complex f55(double _Complex a0) { return csqrt(a0); }

float _Complex f56(float _Complex a0) { return csqrtf(a0); }

long double _Complex f57(long double _Complex a0) { return csqrtl(a0); }

double _Complex f58(double _Complex a0) { return conj(a0); }

float _Complex f59(float _Complex a0) { return conjf(a0); }

long double _Complex f60(long double _Complex a0) { return conjl(a0); }

double _Complex f61(double _Complex a0) { return cproj(a0); }

float _Complex f62(float _Complex a0) { return cprojf(a0); }

long double _Complex f63(long double _Complex a0) { return cprojl(a0); }

double _Complex f64(double _Complex a0, double _Complex a1) {
  return cpow(a0, a1);
}

float _Complex f65(float _Complex a0, float _Complex a1) {
  return cpowf(a0, a1);
}

long double _Complex f66(long double _Complex a0, long double _Complex a1) {
  return cpowl(a0, a1);
}

#ifdef __linux__
double _Complex f67(double _Complex a0) { return clog10(a0); }

float _Complex f68(float _Complex a0) { return clog10f(a0); }

long double _Complex f69(long double _Complex a0) { return clog10l(a0); }
#endif
