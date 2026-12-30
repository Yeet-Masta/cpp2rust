// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cmath>
#include <cstdio>
template <class T> void all(T x, T y) {
  int e;
  T ip;
  int q;
  printf("%g %g %g %g %g %g\n", (double)std::sqrt(x), (double)std::sin(x),
         (double)std::cos(x), (double)std::tan(x), (double)std::exp(x),
         (double)std::log(x));
  printf("%g %g %g %g %g %g\n", (double)std::asinh(x), (double)std::acosh(x),
         (double)std::atanh(y), (double)std::erf(x), (double)std::tgamma(x),
         (double)std::lgamma(x));
  printf("%g %g %g %g %g\n", (double)std::pow(x, y), (double)std::fmod(x, y),
         (double)std::remainder(x, y), (double)std::hypot(x, y),
         (double)std::fma(x, y, x));
  printf("%g %d ", (double)std::frexp(x, &e), e);
  printf("%g %g ", (double)std::modf(x, &ip), (double)ip);
  printf("%g %d\n", (double)std::remquo(x, y, &q), q & 7);
  printf("%g %g %g %d %g\n", (double)std::ldexp(x, 3),
         (double)std::scalbn(x, -1), (double)std::logb(x), std::ilogb(x),
         (double)std::nextafter(x, y));
  printf("%ld %lld %ld %g %g %g\n", std::lround(x), std::llround(y),
         std::lrint(x), (double)std::rint(x), (double)std::nearbyint(y),
         (double)std::fdim(x, y));
  printf("%d %d %d %d %d %d\n", std::isnan(x), std::isinf(x), std::isnormal(x),
         std::signbit(y), std::fpclassify(x) == FP_NORMAL,
         std::isgreater(x, y));
}
int main() {
  all(2.5, 0.75);
  all(2.5f, 0.75f);
  all(2.5L, 0.75L);
  all(1e3, -3.5);
  int i = 4;
  printf("%g %g %g %g %g\n", std::sqrt(i), std::sin(i), std::floor(i),
         std::exp(i), std::pow(i, 2));
  printf("%d %g %g\n", std::isnan(NAN), (double)sqrtl(9.0L),
         (double)std::abs(-2.5L));
  double d;
  printf("%g %g\n", modf(-3.25, &d), d);
}
