// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <math.h>

double f1(double x) { return cos(x); }

double f2(double x) { return round(x); }

double f3(double x) { return sin(x); }

double f4(double x) { return sqrt(x); }

double f5(double x) { return cbrt(x); }

double f6(double x) { return fabs(x); }

double f7(double x) { return floor(x); }

double f8(double x) { return ceil(x); }

double f9(double x) { return trunc(x); }

double f10(double x) { return exp(x); }

double f11(double x) { return exp2(x); }

double f12(double x) { return expm1(x); }

double f13(double x) { return log(x); }

double f14(double x) { return log10(x); }

double f15(double x) { return log1p(x); }

double f16(double x) { return tan(x); }

double f17(double x) { return asin(x); }

double f18(double x) { return acos(x); }

double f19(double x) { return atan(x); }

double f20(double x) { return sinh(x); }

double f21(double x) { return cosh(x); }

double f22(double x) { return tanh(x); }

double f23(double x, double y) { return pow(x, y); }

double f24(double x, double y) { return fmod(x, y); }

double f25(double x, double y) { return atan2(x, y); }

double f26(double x, double y) { return hypot(x, y); }

double f27(double x, double y) { return fmin(x, y); }

double f28(double x, double y) { return fmax(x, y); }

double f29(double x, double y) { return copysign(x, y); }

float f30(float x) { return sqrtf(x); }

float f31(float x) { return cbrtf(x); }

float f32(float x) { return fabsf(x); }

float f33(float x) { return floorf(x); }

float f34(float x) { return ceilf(x); }

float f35(float x) { return truncf(x); }

float f36(float x) { return expf(x); }

float f37(float x) { return exp2f(x); }

float f38(float x) { return expm1f(x); }

float f39(float x) { return logf(x); }

float f40(float x) { return log10f(x); }

float f41(float x) { return log1pf(x); }

float f42(float x) { return tanf(x); }

float f43(float x) { return asinf(x); }

float f44(float x) { return acosf(x); }

float f45(float x) { return atanf(x); }

float f46(float x) { return sinhf(x); }

float f47(float x) { return coshf(x); }

float f48(float x) { return tanhf(x); }

float f49(float x) { return sinf(x); }

float f50(float x) { return cosf(x); }

float f51(float x) { return roundf(x); }

float f52(float x) { return log2f(x); }

float f53(float x, float y) { return powf(x, y); }

float f54(float x, float y) { return fmodf(x, y); }

float f55(float x, float y) { return atan2f(x, y); }

float f56(float x, float y) { return hypotf(x, y); }

float f57(float x, float y) { return fminf(x, y); }

float f58(float x, float y) { return fmaxf(x, y); }

float f59(float x, float y) { return copysignf(x, y); }

long f60(double x) { return lround(x); }

long f61(float x) { return lroundf(x); }

long double f62(long double x) { return cosl(x); }

long double f63(long double x) { return sinl(x); }

long double f64(long double x) { return tanl(x); }

long double f65(long double x) { return acosl(x); }

long double f66(long double x) { return asinl(x); }

long double f67(long double x) { return atanl(x); }

long double f68(long double x) { return coshl(x); }

long double f69(long double x) { return sinhl(x); }

long double f70(long double x) { return tanhl(x); }

long double f71(long double x) { return expl(x); }

long double f72(long double x) { return exp2l(x); }

long double f73(long double x) { return expm1l(x); }

long double f74(long double x) { return logl(x); }

long double f75(long double x) { return log10l(x); }

double f76(double x) { return log2(x); }

long double f77(long double x) { return log2l(x); }

long double f78(long double x) { return log1pl(x); }

long double f79(long double x) { return sqrtl(x); }

long double f80(long double x) { return cbrtl(x); }

long double f81(long double x) { return ceill(x); }

long double f82(long double x) { return floorl(x); }

long double f83(long double x) { return truncl(x); }

long double f84(long double x) { return roundl(x); }

long double f85(long double x) { return fabsl(x); }

double f86(double x) { return rint(x); }

float f87(float x) { return rintf(x); }

long double f88(long double x) { return rintl(x); }

double f89(double x) { return nearbyint(x); }

float f90(float x) { return nearbyintf(x); }

long double f91(long double x) { return nearbyintl(x); }

double f92(double x) { return acosh(x); }

float f93(float x) { return acoshf(x); }

long double f94(long double x) { return acoshl(x); }

double f95(double x) { return asinh(x); }

float f96(float x) { return asinhf(x); }

long double f97(long double x) { return asinhl(x); }

double f98(double x) { return atanh(x); }

float f99(float x) { return atanhf(x); }

long double f100(long double x) { return atanhl(x); }

double f101(double x) { return erf(x); }

float f102(float x) { return erff(x); }

long double f103(long double x) { return erfl(x); }

double f104(double x) { return erfc(x); }

float f105(float x) { return erfcf(x); }

long double f106(long double x) { return erfcl(x); }

double f107(double x) { return lgamma(x); }

float f108(float x) { return lgammaf(x); }

long double f109(long double x) { return lgammal(x); }

double f110(double x) { return logb(x); }

float f111(float x) { return logbf(x); }

long double f112(long double x) { return logbl(x); }

double f113(double x) { return tgamma(x); }

float f114(float x) { return tgammaf(x); }

long double f115(long double x) { return tgammal(x); }

long double f116(long double x, long double y) { return powl(x, y); }

long double f117(long double x, long double y) { return hypotl(x, y); }

long double f118(long double x, long double y) { return atan2l(x, y); }

long double f119(long double x, long double y) { return fmaxl(x, y); }

long double f120(long double x, long double y) { return fminl(x, y); }

long double f121(long double x, long double y) { return copysignl(x, y); }

double f122(double x, double y) { return fdim(x, y); }

float f123(float x, float y) { return fdimf(x, y); }

long double f124(long double x, long double y) { return fdiml(x, y); }

double f125(double x, double y) { return nextafter(x, y); }

float f126(float x, float y) { return nextafterf(x, y); }

long double f127(long double x, long double y) { return nextafterl(x, y); }

double f128(double x, double y) { return remainder(x, y); }

float f129(float x, float y) { return remainderf(x, y); }

long double f130(long double x, long double y) { return remainderl(x, y); }

double f131(double x, long double y) { return nexttoward(x, y); }

float f132(float x, long double y) { return nexttowardf(x, y); }

long double f133(long double x, long double y) { return nexttowardl(x, y); }

long double f134(long double x, long double y) { return fmodl(x, y); }

double f135(double x, double y, double z) { return fma(x, y, z); }

float f136(float x, float y, float z) { return fmaf(x, y, z); }

long double f137(long double x, long double y, long double z) {
  return fmal(x, y, z);
}

int f138(double x) { return ilogb(x); }

int f139(float x) { return ilogbf(x); }

int f140(long double x) { return ilogbl(x); }

double f141(double x, int y) { return scalbn(x, y); }

float f142(float x, int y) { return scalbnf(x, y); }

long double f143(long double x, int y) { return scalbnl(x, y); }

double f144(double x, int y) { return ldexp(x, y); }

float f145(float x, int y) { return ldexpf(x, y); }

long double f146(long double x, int y) { return ldexpl(x, y); }

double f147(double x, long y) { return scalbln(x, y); }

float f148(float x, long y) { return scalblnf(x, y); }

long double f149(long double x, long y) { return scalblnl(x, y); }

long f150(long double x) { return lroundl(x); }

long long f151(double x) { return llround(x); }

long long f152(float x) { return llroundf(x); }

long long f153(long double x) { return llroundl(x); }

long f154(double x) { return lrint(x); }

long f155(float x) { return lrintf(x); }

long f156(long double x) { return lrintl(x); }

long long f157(double x) { return llrint(x); }

long long f158(float x) { return llrintf(x); }

long long f159(long double x) { return llrintl(x); }

double f160(double x, int *y) { return frexp(x, y); }

float f161(float x, int *y) { return frexpf(x, y); }

long double f162(long double x, int *y) { return frexpl(x, y); }

double f163(double x, double y, int *z) { return remquo(x, y, z); }

float f164(float x, float y, int *z) { return remquof(x, y, z); }

long double f165(long double x, long double y, int *z) {
  return remquol(x, y, z);
}

double f166(double x, double *y) { return modf(x, y); }

float f167(float x, float *y) { return modff(x, y); }

long double f168(long double x, long double *y) { return modfl(x, y); }

double f169(const char *tag) { return nan(tag); }

float f170(const char *tag) { return nanf(tag); }

long double f171(const char *tag) { return nanl(tag); }

#ifdef __linux__
double f172(long double a0, long double a1) { return daddl(a0, a1); }

double f173(long double a0, long double a1) { return dsubl(a0, a1); }

double f174(long double a0, long double a1) { return dmull(a0, a1); }

double f175(long double a0, long double a1) { return ddivl(a0, a1); }

double f176(long double a0) { return dsqrtl(a0); }

double f177(long double a0, long double a1, long double a2) {
  return dfmal(a0, a1, a2);
}
#endif
