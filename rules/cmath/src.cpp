// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cmath>

int f1(int x) { return std::abs(x); }

long f2(long x) { return std::abs(x); }

long long f3(long long x) { return std::abs(x); }

double f4(double x) { return std::log2(x); }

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
