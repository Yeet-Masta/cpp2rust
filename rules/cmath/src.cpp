// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cmath>

int f1(int x) { return std::abs(x); }

long f2(long x) { return std::abs(x); }

long long f3(long long x) { return std::abs(x); }

double f5(int x) { return std::log2(x); }

double f6(double x) { return std::abs(x); }

float f7(float x) { return std::abs(x); }

float f8(float x) { return std::sqrt(x); }

float f9(float x) { return std::cbrt(x); }

float f10(float x) { return std::fabs(x); }

float f11(float x) { return std::floor(x); }

float f12(float x) { return std::ceil(x); }

float f13(float x) { return std::trunc(x); }

float f14(float x) { return std::exp(x); }

float f15(float x) { return std::exp2(x); }

float f16(float x) { return std::expm1(x); }

float f17(float x) { return std::log(x); }

float f18(float x) { return std::log10(x); }

float f19(float x) { return std::log1p(x); }

float f20(float x) { return std::tan(x); }

float f21(float x) { return std::asin(x); }

float f22(float x) { return std::acos(x); }

float f23(float x) { return std::atan(x); }

float f24(float x) { return std::sinh(x); }

float f25(float x) { return std::cosh(x); }

float f26(float x) { return std::tanh(x); }

float f27(float x) { return std::sin(x); }

float f28(float x) { return std::cos(x); }

float f29(float x) { return std::round(x); }

float f30(float x) { return std::log2(x); }

float f31(float x, float y) { return std::pow(x, y); }

float f32(float x, float y) { return std::fmod(x, y); }

float f33(float x, float y) { return std::atan2(x, y); }

float f34(float x, float y) { return std::hypot(x, y); }

float f35(float x, float y) { return std::fmin(x, y); }

float f36(float x, float y) { return std::fmax(x, y); }

float f37(float x, float y) { return std::copysign(x, y); }

long f38(float x) { return std::lround(x); }

double f39(int x) { return std::sqrt(x); }

double f40(double x, int y) { return std::pow(x, y); }

double f41(int x, double y) { return std::pow(x, y); }

double f42(int x, int y) { return std::pow(x, y); }

double f43(float x, int y) { return std::pow(x, y); }

bool f44(float x) { return std::isnan(x); }

bool f45(double x) { return std::isnan(x); }

bool f46(float x) { return std::isinf(x); }

bool f47(double x) { return std::isinf(x); }

bool f48(float x) { return std::isfinite(x); }

bool f49(double x) { return std::isfinite(x); }

bool f50(float x) { return std::signbit(x); }

bool f51(double x) { return std::signbit(x); }

long double f52(long double x) { return std::cos(x); }

long double f53(long double x) { return std::sin(x); }

long double f54(long double x) { return std::tan(x); }

long double f55(long double x) { return std::acos(x); }

long double f56(long double x) { return std::asin(x); }

long double f57(long double x) { return std::atan(x); }

long double f58(long double x) { return std::cosh(x); }

long double f59(long double x) { return std::sinh(x); }

long double f60(long double x) { return std::tanh(x); }

long double f61(long double x) { return std::exp(x); }

long double f62(long double x) { return std::exp2(x); }

long double f63(long double x) { return std::expm1(x); }

long double f64(long double x) { return std::log(x); }

long double f65(long double x) { return std::log10(x); }

long double f66(long double x) { return std::log2(x); }

long double f67(long double x) { return std::log1p(x); }

long double f68(long double x) { return std::sqrt(x); }

long double f69(long double x) { return std::cbrt(x); }

long double f70(long double x) { return std::ceil(x); }

long double f71(long double x) { return std::floor(x); }

long double f72(long double x) { return std::trunc(x); }

long double f73(long double x) { return std::round(x); }

long double f74(long double x) { return std::fabs(x); }

float f75(float x) { return std::rint(x); }

long double f76(long double x) { return std::rint(x); }

float f77(float x) { return std::nearbyint(x); }

long double f78(long double x) { return std::nearbyint(x); }

float f79(float x) { return std::acosh(x); }

long double f80(long double x) { return std::acosh(x); }

float f81(float x) { return std::asinh(x); }

long double f82(long double x) { return std::asinh(x); }

float f83(float x) { return std::atanh(x); }

long double f84(long double x) { return std::atanh(x); }

float f85(float x) { return std::erf(x); }

long double f86(long double x) { return std::erf(x); }

float f87(float x) { return std::erfc(x); }

long double f88(long double x) { return std::erfc(x); }

float f89(float x) { return std::lgamma(x); }

long double f90(long double x) { return std::lgamma(x); }

float f91(float x) { return std::logb(x); }

long double f92(long double x) { return std::logb(x); }

float f93(float x) { return std::tgamma(x); }

long double f94(long double x) { return std::tgamma(x); }

long double f95(long double x, long double y) { return std::pow(x, y); }

long double f96(long double x, long double y) { return std::hypot(x, y); }

long double f97(long double x, long double y) { return std::atan2(x, y); }

long double f98(long double x, long double y) { return std::fmax(x, y); }

long double f99(long double x, long double y) { return std::fmin(x, y); }

long double f100(long double x, long double y) { return std::copysign(x, y); }

float f101(float x, float y) { return std::fdim(x, y); }

long double f102(long double x, long double y) { return std::fdim(x, y); }

float f103(float x, float y) { return std::nextafter(x, y); }

long double f104(long double x, long double y) { return std::nextafter(x, y); }

float f105(float x, float y) { return std::remainder(x, y); }

long double f106(long double x, long double y) { return std::remainder(x, y); }

float f107(float x, long double y) { return std::nexttoward(x, y); }

long double f108(long double x, long double y) { return std::nexttoward(x, y); }

long double f109(long double x, long double y) { return std::fmod(x, y); }

float f110(float x, float y, float z) { return std::fma(x, y, z); }

long double f111(long double x, long double y, long double z) {
  return std::fma(x, y, z);
}

int f112(float x) { return std::ilogb(x); }

int f113(long double x) { return std::ilogb(x); }

float f114(float x, int y) { return std::scalbn(x, y); }

long double f115(long double x, int y) { return std::scalbn(x, y); }

float f116(float x, int y) { return std::ldexp(x, y); }

long double f117(long double x, int y) { return std::ldexp(x, y); }

float f118(float x, long y) { return std::scalbln(x, y); }

long double f119(long double x, long y) { return std::scalbln(x, y); }

long f120(long double x) { return std::lround(x); }

long long f121(float x) { return std::llround(x); }

long long f122(long double x) { return std::llround(x); }

long f123(float x) { return std::lrint(x); }

long f124(long double x) { return std::lrint(x); }

long long f125(float x) { return std::llrint(x); }

long long f126(long double x) { return std::llrint(x); }

float f127(float x, int *y) { return std::frexp(x, y); }

long double f128(long double x, int *y) { return std::frexp(x, y); }

float f129(float x, float y, int *z) { return std::remquo(x, y, z); }

long double f130(long double x, long double y, int *z) {
  return std::remquo(x, y, z);
}

float f131(float x, float *y) { return std::modf(x, y); }

long double f132(long double x, long double *y) { return std::modf(x, y); }

long double f133(long double x) { return std::abs(x); }

int f134(float x) { return std::fpclassify(x); }

int f135(double x) { return std::fpclassify(x); }

int f136(long double x) { return std::fpclassify(x); }

bool f137(float x) { return std::isnormal(x); }

bool f138(double x) { return std::isnormal(x); }

bool f139(long double x) { return std::isnormal(x); }

bool f140(long double x) { return std::isnan(x); }

bool f141(long double x) { return std::isinf(x); }

bool f142(long double x) { return std::isfinite(x); }

bool f143(long double x) { return std::signbit(x); }

bool f144(float x, float y) { return std::isgreater(x, y); }

bool f145(double x, double y) { return std::isgreater(x, y); }

bool f146(long double x, long double y) { return std::isgreater(x, y); }

bool f147(float x, float y) { return std::isgreaterequal(x, y); }

bool f148(double x, double y) { return std::isgreaterequal(x, y); }

bool f149(long double x, long double y) { return std::isgreaterequal(x, y); }

bool f150(float x, float y) { return std::isless(x, y); }

bool f151(double x, double y) { return std::isless(x, y); }

bool f152(long double x, long double y) { return std::isless(x, y); }

bool f153(float x, float y) { return std::islessequal(x, y); }

bool f154(double x, double y) { return std::islessequal(x, y); }

bool f155(long double x, long double y) { return std::islessequal(x, y); }

bool f156(float x, float y) { return std::islessgreater(x, y); }

bool f157(double x, double y) { return std::islessgreater(x, y); }

bool f158(long double x, long double y) { return std::islessgreater(x, y); }

bool f159(float x, float y) { return std::isunordered(x, y); }

bool f160(double x, double y) { return std::isunordered(x, y); }

bool f161(long double x, long double y) { return std::isunordered(x, y); }
