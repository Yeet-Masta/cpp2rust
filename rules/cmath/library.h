// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <cmath> for operands of different types, or of integers, and
// the special functions; see rules/algorithm/library.h.
#include <bits/functexcept.h>
#include <cmath>
#include <limits>

template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type fmod(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::fmod(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type atan2(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::atan2(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type pow(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::pow(static_cast<R>(x), static_cast<R>(y));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
sin(T x) {
  return std::sin(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
cos(T x) {
  return std::cos(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
tan(T x) {
  return std::tan(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
asin(T x) {
  return std::asin(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
acos(T x) {
  return std::acos(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
atan(T x) {
  return std::atan(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
sinh(T x) {
  return std::sinh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
cosh(T x) {
  return std::cosh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
tanh(T x) {
  return std::tanh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
exp(T x) {
  return std::exp(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
log(T x) {
  return std::log(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
log10(T x) {
  return std::log10(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
fabs(T x) {
  return std::fabs(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
ceil(T x) {
  return std::ceil(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
floor(T x) {
  return std::floor(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
ldexp(T x, int n) {
  return std::ldexp(static_cast<double>(x), n);
}

#if __cplusplus >= 201103L
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type hypot(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::hypot(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type fmax(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::fmax(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type fmin(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::fmin(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type fdim(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::fdim(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type copysign(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::copysign(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type remainder(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::remainder(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type nextafter(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::nextafter(static_cast<R>(x), static_cast<R>(y));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
asinh(T x) {
  return std::asinh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
acosh(T x) {
  return std::acosh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
atanh(T x) {
  return std::atanh(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
exp2(T x) {
  return std::exp2(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
expm1(T x) {
  return std::expm1(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
log1p(T x) {
  return std::log1p(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
cbrt(T x) {
  return std::cbrt(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
erf(T x) {
  return std::erf(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
erfc(T x) {
  return std::erfc(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
tgamma(T x) {
  return std::tgamma(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
lgamma(T x) {
  return std::lgamma(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
trunc(T x) {
  return std::trunc(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
round(T x) {
  return std::round(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
rint(T x) {
  return std::rint(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
nearbyint(T x) {
  return std::nearbyint(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
logb(T x) {
  return std::logb(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
scalbn(T x, int n) {
  return std::scalbn(static_cast<double>(x), n);
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, int>::__type
ilogb(T x) {
  return std::ilogb(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, long>::__type
lround(T x) {
  return std::lround(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value,
                                long long>::__type
llround(T x) {
  return std::llround(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, long>::__type
lrint(T x) {
  return std::lrint(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value,
                                long long>::__type
llrint(T x) {
  return std::llrint(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, int>::__type
fpclassify(T x) {
  return std::fpclassify(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, bool>::__type
isnan(T x) {
  return std::isnan(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, bool>::__type
isinf(T x) {
  return std::isinf(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, bool>::__type
isfinite(T x) {
  return std::isfinite(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, bool>::__type
isnormal(T x) {
  return std::isnormal(static_cast<double>(x));
}
template <class T>
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, bool>::__type
signbit(T x) {
  return std::signbit(static_cast<double>(x));
}

// [sf.cmath]. They are calculated as double. The functions __x are not of the
// standard library.
constexpr double __pi = 3.14159265358979323846;
constexpr double __euler = 0.57721566490153286061;
constexpr double __epsilon = std::numeric_limits<double>::epsilon();
constexpr double __infinity = std::numeric_limits<double>::infinity();
constexpr double __nan = std::numeric_limits<double>::quiet_NaN();

// The polynomials follow from their recurrences.
inline double __assoc_laguerre(unsigned n, unsigned m, double x) {
  if (x < 0) {
    std::__throw_domain_error("negative argument of a Laguerre polynomial");
  }
  if (std::isnan(x)) {
    return __nan;
  }
  double last = 0;
  double value = 1;
  for (unsigned k = 0; k < n; ++k) {
    const double next = ((2.0 * k + 1.0 + m - x) * value -
                         (static_cast<double>(k) + m) * last) /
                        (k + 1.0);
    last = value;
    value = next;
  }
  return value;
}

inline double __hermite(unsigned n, double x) {
  if (std::isnan(x)) {
    return __nan;
  }
  double last = 0;
  double value = 1;
  for (unsigned k = 0; k < n; ++k) {
    const double next = 2 * (x * value - k * last);
    last = value;
    value = next;
  }
  return value;
}

inline double __assoc_legendre(unsigned l, unsigned m, double x) {
  if (std::isnan(x)) {
    return __nan;
  }
  if (m > l) {
    return 0;
  }
  double last = 0;
  double value = 1;
  const double root = std::sqrt((1 - x) * (1 + x));
  for (unsigned k = 0; k < m; ++k) {
    value *= (2.0 * k + 1.0) * root;
  }
  for (unsigned k = m; k < l; ++k) {
    const double next =
        ((2.0 * k + 1.0) * x * value - (static_cast<double>(k) + m) * last) /
        (k - m + 1.0);
    last = value;
    value = next;
  }
  return value;
}

// The recurrence of the normalized functions, which don't overflow.
inline double __sph_legendre(unsigned l, unsigned m, double theta) {
  if (std::isnan(theta)) {
    return __nan;
  }
  if (m > l) {
    return 0;
  }
  const double x = std::cos(theta);
  const double root = std::fabs(std::sin(theta));
  double last = 0;
  double value = std::sqrt((2.0 * m + 1.0) / (4 * __pi));
  for (unsigned k = 1; k <= m; ++k) {
    value *= -root * std::sqrt((2.0 * k - 1.0) / (2.0 * k));
  }
  const double mm = static_cast<double>(m) * m;
  double factor = 0;
  for (unsigned k = m + 1; k <= l; ++k) {
    const double kk = static_cast<double>(k) * k;
    const double next_factor = std::sqrt((4 * kk - 1) / (kk - mm));
    const double next =
        next_factor * (x * value - (factor == 0 ? 0 : last / factor));
    last = value;
    value = next;
    factor = next_factor;
  }
  return value;
}

// log(gamma(x)) less its approximation by Stirling, for big x.
inline double __stirling_rest(double x) {
  const double r = 1 / (x * x);
  return (1.0 / 12 -
          r * (1.0 / 360 -
               r * (1.0 / 1260 - r * (1.0 / 1680 - r * (1.0 / 1188))))) /
         x;
}

inline double __beta(double x, double y) {
  if (std::isnan(x) || std::isnan(y)) {
    return __nan;
  }
  const double a = x < y ? x : y;
  const double b = x < y ? y : x;
  const double sum = a + b;
  if (sum < 170) {
    return std::tgamma(a) * (std::tgamma(b) / std::tgamma(sum));
  }
  if (a < 15) {
    return std::tgamma(a) * std::pow(b / sum, b - 0.5) * std::pow(sum, -a) *
           std::exp(a + __stirling_rest(b) - __stirling_rest(sum));
  }
  return std::sqrt(2 * __pi / b) * std::pow(a / sum, a - 0.5) *
         std::pow(b / sum, b) *
         std::exp(__stirling_rest(a) + __stirling_rest(b) -
                  __stirling_rest(sum));
}

// The symmetric elliptic integrals of Carlson.
inline double __max_of_3(double x, double y, double z) {
  return std::fmax(std::fabs(x), std::fmax(std::fabs(y), std::fabs(z)));
}

inline double __carlson_rc(double x, double y) {
  while (true) {
    const double mean = (x + 2 * y) / 3;
    const double s = (y - mean) / mean;
    if (std::fabs(s) < 1e-3) {
      const double series =
          1 + s * s *
                  (3.0 / 10 +
                   s * (1.0 / 7 +
                        s * (3.0 / 8 + s * (9.0 / 22 + s * 159.0 / 208))));
      return series / std::sqrt(mean);
    }
    const double lambda = 2 * std::sqrt(x) * std::sqrt(y) + y;
    x = (x + lambda) / 4;
    y = (y + lambda) / 4;
  }
}

inline double __carlson_rf(double x, double y, double z) {
  while (true) {
    const double mean = (x + y + z) / 3;
    const double dx = 1 - x / mean;
    const double dy = 1 - y / mean;
    const double dz = 1 - z / mean;
    if (__max_of_3(dx, dy, dz) < 1e-3) {
      const double e2 = dx * dy - dz * dz;
      const double e3 = dx * dy * dz;
      return (1 - e2 / 10 + e3 / 14 + e2 * e2 / 24 - 3 * e2 * e3 / 44) /
             std::sqrt(mean);
    }
    const double lambda = std::sqrt(x) * std::sqrt(y) +
                          std::sqrt(x) * std::sqrt(z) +
                          std::sqrt(y) * std::sqrt(z);
    x = (x + lambda) / 4;
    y = (y + lambda) / 4;
    z = (z + lambda) / 4;
  }
}

// That of the third kind, whose case p = z is that of the second.
inline double __carlson_rj(double x, double y, double z, double p) {
  double sum = 0;
  double scale = 1;
  while (true) {
    const double mean = (x + y + z + 2 * p) / 5;
    const double dx = 1 - x / mean;
    const double dy = 1 - y / mean;
    const double dz = 1 - z / mean;
    const double dp = -(dx + dy + dz) / 2;
    if (__max_of_3(dx, dy, std::fmax(std::fabs(dz), std::fabs(dp))) < 1e-3) {
      const double e2 = dx * dy + dx * dz + dy * dz - 3 * dp * dp;
      const double e3 = dx * dy * dz + 2 * e2 * dp + 4 * dp * dp * dp;
      const double e4 = (2 * dx * dy * dz + e2 * dp + 3 * dp * dp * dp) * dp;
      const double e5 = dx * dy * dz * dp * dp;
      return 3 * sum + scale *
                           (1 - 3 * e2 / 14 + e3 / 6 + 9 * e2 * e2 / 88 -
                            3 * e4 / 22 - 9 * e2 * e3 / 52 + 3 * e5 / 26) /
                           (mean * std::sqrt(mean));
    }
    const double rx = std::sqrt(x);
    const double ry = std::sqrt(y);
    const double rz = std::sqrt(z);
    const double lambda = rx * ry + rx * rz + ry * rz;
    const double alpha = p * (rx + ry + rz) + rx * ry * rz;
    const double beta = p * (p + lambda) * (p + lambda);
    sum += scale * __carlson_rc(alpha * alpha, beta);
    scale /= 4;
    x = (x + lambda) / 4;
    y = (y + lambda) / 4;
    z = (z + lambda) / 4;
    p = (p + lambda) / 4;
  }
}

inline void __check_modulus(double k) {
  if (std::fabs(k) > 1) {
    std::__throw_domain_error("modulus of an elliptic integral out of range");
  }
}

inline double __comp_ellint_1(double k) {
  if (std::isnan(k) || std::fabs(k) >= 1) {
    return __nan;
  }
  return __carlson_rf(0, (1 - k) * (1 + k), 1);
}

inline double __comp_ellint_2(double k) {
  if (std::isnan(k)) {
    return __nan;
  }
  if (std::fabs(k) == 1) {
    return 1;
  }
  __check_modulus(k);
  const double y = (1 - k) * (1 + k);
  return __carlson_rf(0, y, 1) - k * k / 3 * __carlson_rj(0, y, 1, 1);
}

inline double __comp_ellint_3(double k, double nu) {
  if (std::isnan(k) || std::isnan(nu)) {
    return __nan;
  }
  if (nu == 1) {
    return __infinity;
  }
  __check_modulus(k);
  if (nu > 1) {
    std::__throw_domain_error("argument of an elliptic integral out of range");
  }
  const double y = (1 - k) * (1 + k);
  return __carlson_rf(0, y, 1) + nu / 3 * __carlson_rj(0, y, 1, 1 - nu);
}

// The incomplete integral with the characteristic nu, or that of the second
// kind, whose argument is reduced to at most pi / 2.
inline double __ellint(int kind, double k, double nu, double phi) {
  if (std::isnan(k) || std::isnan(nu) || std::isnan(phi)) {
    return __nan;
  }
  __check_modulus(k);
  const double periods = std::floor(phi / __pi + 0.5);
  const double rest = phi - periods * __pi;
  const double s = std::sin(rest);
  const double c = std::cos(rest);
  const double y = (1 - k * s) * (1 + k * s);
  double value = s * __carlson_rf(c * c, y, 1);
  if (kind == 2) {
    value -= k * k * s * s * s / 3 * __carlson_rj(c * c, y, 1, 1);
  } else if (kind == 3) {
    const double p = 1 - nu * s * s;
    if (p <= 0) {
      std::__throw_domain_error(
          "argument of an elliptic integral out of range");
    }
    value += nu * s * s * s / 3 * __carlson_rj(c * c, y, 1, p);
  }
  if (periods != 0) {
    value += 2 * periods *
             (kind == 1   ? __comp_ellint_1(k)
              : kind == 2 ? __comp_ellint_2(k)
                          : __comp_ellint_3(k, nu));
  }
  return value;
}

inline double __expint(double x) {
  if (std::isnan(x)) {
    return __nan;
  }
  if (x == 0) {
    return -__infinity;
  }
  if (x < -1) {
    // The continued fraction, by the method of Lentz.
    double b = 1 - x;
    double c = __infinity;
    double d = 1 / b;
    double value = d;
    for (int i = 1; i < 1000; ++i) {
      const double a = -static_cast<double>(i) * i;
      b += 2;
      d = 1 / (a * d + b);
      c = b + a / c;
      value *= c * d;
      if (std::fabs(c * d - 1) < __epsilon) {
        break;
      }
    }
    return -value * std::exp(x);
  }
  if (x > 40) {
    double sum = 1;
    double term = 1;
    for (int i = 1; i < x; ++i) {
      term *= i / x;
      if (term < __epsilon / 4) {
        break;
      }
      sum += term;
    }
    return x > 709 ? std::exp(x / 2) * (std::exp(x / 2) / x) * sum
                   : std::exp(x) / x * sum;
  }
  double sum = 0;
  double term = 1;
  for (int i = 1; i < 1000; ++i) {
    term *= x / i;
    sum += term / i;
    if (std::fabs(term) < __epsilon / 4 * std::fabs(sum)) {
      break;
    }
  }
  return __euler + std::log(std::fabs(x)) + sum;
}

// The alternating series, as Borwein accelerates it, and the reflection.
inline double __riemann_zeta(double s) {
  if (std::isnan(s)) {
    return __nan;
  }
  if (s == 1) {
    return __infinity;
  }
  if (s < 0) {
    // sin(pi s / 2), from the distance to an even number.
    const double rest = std::remainder(s, 2.0);
    const double sign = std::fmod(s - rest, 4.0) == 0 ? 1 : -1;
    const double value =
        2 * sign * std::sin(__pi / 2 * rest) * __riemann_zeta(1 - s);
    return s > -150 ? value * std::pow(2 * __pi, s - 1) * std::tgamma(1 - s)
                    : value * std::exp(std::lgamma(1 - s) +
                                       (s - 1) * std::log(2 * __pi));
  }
  constexpr int kTerms = 24;
  double sums[kTerms + 1];
  double term = 1;
  double sum = 0;
  for (int i = 0; i <= kTerms; ++i) {
    sum += term;
    sums[i] = sum;
    term *= 4.0 * (kTerms + i) * (kTerms - i) / ((2 * i + 1) * (2 * i + 2));
  }
  double value = 0;
  for (int i = kTerms - 1; i >= 0; --i) {
    const double part = (1 - sums[i] / sum) * std::pow(i + 1.0, -s);
    value += i % 2 == 0 ? part : -part;
  }
  return -value / std::expm1((1 - s) * std::log(2.0));
}

inline void __check_bessel(double nu, double x) {
  if (nu < 0 || x < 0) {
    std::__throw_domain_error("argument of a Bessel function out of range");
  }
}

// The functions of the order mu, which is at most 1/2, and of mu + 1: y for
// the Bessel functions of the second kind, or k for the modified ones.
struct __bessel_pair {
  double first;
  double second;
};

// The series of Temme for x up to 2.
inline __bessel_pair __temme(double mu, double x, bool modified) {
  // 1 / gamma(1 + z) is the sum of even[i] z^2i - odd[i] z^(2i + 1).
  const double even[] = {1,
                         -0.6558780715202539,
                         0.16653861138229148,
                         -0.009621971527876973,
                         -0.0011651675918590652,
                         0.0001280502823881162,
                         -1.2504934821426706e-06,
                         -2.0563384169776071e-07,
                         5.0020076444692229e-09,
                         1.0434267116911005e-10,
                         -3.696805618642206e-12};
  const double odd[] = {
      -0.57721566490153287,    0.042002635034095237,    0.042197734555544333,
      -0.0072189432466630999,  0.00021524167411495098,  2.0134854780788239e-05,
      -1.1330272319816959e-06, -6.1160951044814161e-09, 1.18127457048702e-09,
      -7.7822634399050708e-12, -5.1003702874544758e-13};
  double g1 = 0;
  double g2 = 0;
  for (int i = 10; i >= 0; --i) {
    g1 = g1 * mu * mu + odd[i];
    g2 = g2 * mu * mu + even[i];
  }
  const double log = std::log(2 / x);
  const double sigma = mu * log;
  const double angle = __pi * mu;
  const double ratio = std::fabs(angle) < 1e-9 ? 1 : angle / std::sin(angle);
  const double sinh = std::fabs(sigma) < 1e-9 ? 1 : std::sinh(sigma) / sigma;
  const double scale = modified ? 1 : 2 / __pi;
  double f = scale * ratio * (std::cosh(sigma) * g1 + sinh * log * g2);
  // gamma(1 + mu) and gamma(1 - mu) are 1 / (g2 - mu g1) and 1 / (g2 + mu g1).
  double p = scale / 2 * std::exp(sigma) / (g2 - mu * g1);
  double q = scale / 2 * std::exp(-sigma) / (g2 + mu * g1);
  const double half =
      std::fabs(angle) < 1e-9 ? 1 : std::sin(angle / 2) / (angle / 2);
  const double r = modified ? 0 : __pi * angle / 2 * half * half;
  const double step = modified ? x * x / 4 : -x * x / 4;
  double c = 1;
  double first = f + r * q;
  double second = p;
  for (int k = 1; k < 1000; ++k) {
    f = (k * f + p + q) / (k * k - mu * mu);
    c *= step / k;
    p /= k - mu;
    q /= k + mu;
    const double g = f + r * q;
    const double part = c * g;
    first += part;
    second += c * (p - k * g);
    if (std::fabs(part) < __epsilon / 4 * std::fabs(first) &&
        std::fabs(part * k) < __epsilon / 4 * std::fabs(second)) {
      break;
    }
  }
  if (modified) {
    return {first, second * 2 / x};
  }
  return {-first, -second * 2 / x};
}

// The values of J and Y, or of I and K, of order nu for a positive x.
struct __bessel_values {
  double regular;
  double irregular;
};

// The expansion for an x much bigger than nu.
inline __bessel_values __bessel_of_big(double nu, double x) {
  const double mu = 4 * nu * nu;
  double term = 1;
  double p = 1;
  double q = 0;
  for (int k = 1; k < 100; ++k) {
    const double odd = 2.0 * k - 1;
    const double next = term * (mu - odd * odd) / (k * 8 * x);
    if (next == 0 || (k > nu && std::fabs(next) >= std::fabs(term))) {
      break;
    }
    term = next;
    if (k % 2 == 1) {
      q += k % 4 == 1 ? term : -term;
    } else {
      p += k % 4 == 0 ? term : -term;
    }
    if (std::fabs(term) < __epsilon / 4) {
      break;
    }
  }
  // The phase is x - (nu / 2 + 1 / 4) pi.
  const double turn = std::fmod(nu / 2 + 0.25, 2.0) * __pi;
  const double c = std::cos(x) * std::cos(turn) + std::sin(x) * std::sin(turn);
  const double s = std::sin(x) * std::cos(turn) - std::cos(x) * std::sin(turn);
  const double scale = std::sqrt(2 / (__pi * x));
  return {scale * (p * c - q * s), scale * (p * s + q * c)};
}

// The method of Steed and Temme.
inline __bessel_values __bessel(double nu, double x) {
  if (x > 25 && x > nu * nu / 8) {
    return __bessel_of_big(nu, x);
  }
  const int count =
      static_cast<int>(x < 2 ? nu + 0.5 : std::fmax(0.0, nu - x + 1.5));
  const double mu = nu - count;
  // The derivative of J divided by it, by its continued fraction.
  const double tiny = 1e-300;
  int sign = 1;
  double b = 2 * nu / x;
  double f = std::fmax(nu / x, tiny);
  double c = f;
  double d = 0;
  for (int i = 0; i < 100000; ++i) {
    b += 2 / x;
    d = b - d;
    d = std::fabs(d) < tiny ? tiny : d;
    c = b - 1 / c;
    c = std::fabs(c) < tiny ? tiny : c;
    d = 1 / d;
    const double change = c * d;
    f *= change;
    if (d < 0) {
      sign = -sign;
    }
    if (std::fabs(change - 1) < __epsilon) {
      break;
    }
  }
  // Downward to mu, from any value of J.
  const double start = sign * 1e-250;
  double j = start;
  double dj = f * j;
  double order = nu;
  for (int i = 0; i < count; ++i) {
    const double lower = order / x * j + dj;
    order -= 1;
    dj = order / x * lower - j;
    j = lower;
    if (std::fabs(j) > 1e250) {
      // Y of the order is beyond the range of double.
      return {0, -__infinity};
    }
  }
  if (j == 0) {
    j = __epsilon * start;
  }
  const double f_mu = dj / j;
  const double wronskian = 2 / (__pi * x);
  double j_mu = 0;
  double y = 0;
  double y1 = 0;
  if (x < 2) {
    const auto pair = __temme(mu, x, false);
    y = pair.first;
    y1 = pair.second;
    j_mu = wronskian / (mu / x * y - y1 - f_mu * y);
  } else {
    // The sum p + i q of the other continued fraction.
    const double square = mu * mu;
    double ar = 0.25 - square;
    double br = 2 * x;
    double bi = 2;
    double p = -0.5 / x;
    double q = 1;
    double norm = p * p + q * q;
    double cr = br + ar / x * q / norm;
    double ci = bi + ar / x * p / norm;
    norm = br * br + bi * bi;
    double dr = br / norm;
    double di = -bi / norm;
    double er = cr * dr - ci * di;
    double ei = cr * di + ci * dr;
    double next = p * er - q * ei;
    q = p * ei + q * er;
    p = next;
    for (int i = 2; i < 100000; ++i) {
      ar += 2 * (i - 1);
      bi += 2;
      dr = ar * dr + br;
      di = ar * di + bi;
      norm = cr * cr + ci * ci;
      cr = br + ar * cr / norm;
      ci = bi - ar * ci / norm;
      norm = dr * dr + di * di;
      dr /= norm;
      di /= -norm;
      er = cr * dr - ci * di;
      ei = cr * di + ci * dr;
      next = p * er - q * ei;
      q = p * ei + q * er;
      p = next;
      if (std::fabs(er - 1) + std::fabs(ei) < __epsilon) {
        break;
      }
    }
    const double g = (p - f_mu) / q;
    j_mu = std::sqrt(wronskian / ((p - f_mu) * g + q));
    j_mu = std::copysign(j_mu, j);
    y = j_mu * g;
    y1 = mu / x * y - y * (p + q / g);
    if (g == 0) {
      y1 = -j_mu * q;
    }
  }
  order = mu;
  for (int i = 0; i < count; ++i) {
    order += 1;
    const double next = 2 * order / x * y1 - y;
    y = y1;
    y1 = next;
  }
  return {start * (j_mu / j), y};
}

// The same for the modified functions.
inline __bessel_values __modified_bessel(double nu, double x) {
  const int count = static_cast<int>(nu + 0.5);
  const double mu = nu - count;
  if (x > 700 && x > nu * nu) {
    double term = 1;
    double sum = 1;
    double alternating = 1;
    for (int k = 1; k < 100; ++k) {
      const double odd = 2.0 * k - 1;
      term *= (4 * nu * nu - odd * odd) / (k * 8 * x);
      if (std::fabs(term) < __epsilon / 4) {
        break;
      }
      sum += term;
      alternating += k % 2 == 1 ? -term : term;
    }
    const double scale = std::exp(x / 2) / std::sqrt(2 * __pi * x);
    return {scale * alternating * std::exp(x / 2),
            std::sqrt(__pi / (2 * x)) * std::exp(-x) * sum};
  }
  double b = 2 * nu / x;
  double f = std::fmax(nu / x, 1e-300);
  double c = f;
  double d = 0;
  for (int i = 0; i < 100000; ++i) {
    b += 2 / x;
    d = 1 / (b + d);
    c = b + 1 / c;
    const double change = c * d;
    f *= change;
    if (std::fabs(change - 1) < __epsilon) {
      break;
    }
  }
  const double start = 1e-250;
  double i_value = start;
  double di = f * i_value;
  double order = nu;
  for (int i = 0; i < count; ++i) {
    const double lower = order / x * i_value + di;
    order -= 1;
    di = order / x * lower + i_value;
    i_value = lower;
    if (i_value > 1e250) {
      return {0, __infinity};
    }
  }
  const double f_mu = di / i_value;
  double k0 = 0;
  double k1 = 0;
  if (x < 2) {
    const auto pair = __temme(mu, x, true);
    k0 = pair.first;
    k1 = pair.second;
  } else {
    double bb = 2 * (1 + x);
    double dd = 1 / bb;
    double change = dd;
    double h = dd;
    double q1 = 0;
    double q2 = 1;
    const double a1 = 0.25 - mu * mu;
    double cc = a1;
    double q = a1;
    double a = -a1;
    double sum = 1 + q * change;
    for (int i = 2; i < 100000; ++i) {
      a -= 2 * (i - 1);
      cc = -a * cc / i;
      const double next = (q1 - bb * q2) / a;
      q1 = q2;
      q2 = next;
      q += cc * next;
      bb += 2;
      dd = 1 / (bb + a * dd);
      change = (bb * dd - 1) * change;
      h += change;
      const double part = q * change;
      sum += part;
      if (std::fabs(part / sum) < __epsilon) {
        break;
      }
    }
    k0 = std::sqrt(__pi / (2 * x)) * std::exp(-x) / sum;
    k1 = k0 * (mu + x + 0.5 - a1 * h) / x;
  }
  const double i_mu = 1 / (x * (f_mu * k0 - mu / x * k0 + k1));
  order = mu;
  for (int i = 0; i < count; ++i) {
    order += 1;
    const double next = 2 * order / x * k1 + k0;
    k0 = k1;
    k1 = next;
  }
  return {start * (i_mu / i_value), k0};
}

inline double __cyl_bessel_j(double nu, double x) {
  __check_bessel(nu, x);
  if (std::isnan(nu) || std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? (nu == 0 ? 1 : 0) : __bessel(nu, x).regular;
}
inline double __cyl_neumann(double nu, double x) {
  __check_bessel(nu, x);
  if (std::isnan(nu) || std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? -__infinity : __bessel(nu, x).irregular;
}
inline double __cyl_bessel_i(double nu, double x) {
  __check_bessel(nu, x);
  if (std::isnan(nu) || std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? (nu == 0 ? 1 : 0) : __modified_bessel(nu, x).regular;
}
inline double __cyl_bessel_k(double nu, double x) {
  __check_bessel(nu, x);
  if (std::isnan(nu) || std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? __infinity : __modified_bessel(nu, x).irregular;
}
inline double __sph_bessel(unsigned n, double x) {
  __check_bessel(0, x);
  if (std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? (n == 0 ? 1 : 0)
                : std::sqrt(__pi / (2 * x)) * __bessel(n + 0.5, x).regular;
}
inline double __sph_neumann(unsigned n, double x) {
  __check_bessel(0, x);
  if (std::isnan(x)) {
    return __nan;
  }
  return x == 0 ? -__infinity
                : std::sqrt(__pi / (2 * x)) * __bessel(n + 0.5, x).irregular;
}
template <class = void> float assoc_laguerref(unsigned n, unsigned m, float x) {
  return static_cast<float>(__assoc_laguerre(n, m, x));
}
template <class = void>
long double assoc_laguerrel(unsigned n, unsigned m, long double x) {
  return static_cast<long double>(__assoc_laguerre(n, m, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type assoc_laguerre(unsigned n, unsigned m,
                                                        T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __assoc_laguerre(n, m, x));
}
template <class = void> float assoc_legendref(unsigned l, unsigned m, float x) {
  return static_cast<float>(__assoc_legendre(l, m, x));
}
template <class = void>
long double assoc_legendrel(unsigned l, unsigned m, long double x) {
  return static_cast<long double>(__assoc_legendre(l, m, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type assoc_legendre(unsigned l, unsigned m,
                                                        T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __assoc_legendre(l, m, x));
}
template <class = void> float betaf(float x, float y) {
  return static_cast<float>(__beta(x, y));
}
template <class = void> long double betal(long double x, long double y) {
  return static_cast<long double>(__beta(x, y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type beta(T x, U y) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __beta(x, y));
}
template <class = void> float comp_ellint_1f(float k) {
  return static_cast<float>(__comp_ellint_1(k));
}
template <class = void> long double comp_ellint_1l(long double k) {
  return static_cast<long double>(__comp_ellint_1(k));
}
template <class T> typename __gnu_cxx::__promote<T>::__type comp_ellint_1(T k) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __comp_ellint_1(k));
}
template <class = void> float comp_ellint_2f(float k) {
  return static_cast<float>(__comp_ellint_2(k));
}
template <class = void> long double comp_ellint_2l(long double k) {
  return static_cast<long double>(__comp_ellint_2(k));
}
template <class T> typename __gnu_cxx::__promote<T>::__type comp_ellint_2(T k) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __comp_ellint_2(k));
}
template <class = void> float comp_ellint_3f(float k, float nu) {
  return static_cast<float>(__comp_ellint_3(k, nu));
}
template <class = void>
long double comp_ellint_3l(long double k, long double nu) {
  return static_cast<long double>(__comp_ellint_3(k, nu));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type comp_ellint_3(T k, U nu) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __comp_ellint_3(k, nu));
}
template <class = void> float cyl_bessel_if(float nu, float x) {
  return static_cast<float>(__cyl_bessel_i(nu, x));
}
template <class = void>
long double cyl_bessel_il(long double nu, long double x) {
  return static_cast<long double>(__cyl_bessel_i(nu, x));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type cyl_bessel_i(T nu, U x) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __cyl_bessel_i(nu, x));
}
template <class = void> float cyl_bessel_jf(float nu, float x) {
  return static_cast<float>(__cyl_bessel_j(nu, x));
}
template <class = void>
long double cyl_bessel_jl(long double nu, long double x) {
  return static_cast<long double>(__cyl_bessel_j(nu, x));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type cyl_bessel_j(T nu, U x) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __cyl_bessel_j(nu, x));
}
template <class = void> float cyl_bessel_kf(float nu, float x) {
  return static_cast<float>(__cyl_bessel_k(nu, x));
}
template <class = void>
long double cyl_bessel_kl(long double nu, long double x) {
  return static_cast<long double>(__cyl_bessel_k(nu, x));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type cyl_bessel_k(T nu, U x) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __cyl_bessel_k(nu, x));
}
template <class = void> float cyl_neumannf(float nu, float x) {
  return static_cast<float>(__cyl_neumann(nu, x));
}
template <class = void>
long double cyl_neumannl(long double nu, long double x) {
  return static_cast<long double>(__cyl_neumann(nu, x));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type cyl_neumann(T nu, U x) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __cyl_neumann(nu, x));
}
template <class = void> float ellint_1f(float k, float phi) {
  return static_cast<float>(__ellint(1, k, 0, phi));
}
template <class = void> long double ellint_1l(long double k, long double phi) {
  return static_cast<long double>(__ellint(1, k, 0, phi));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type ellint_1(T k, U phi) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __ellint(1, k, 0, phi));
}
template <class = void> float ellint_2f(float k, float phi) {
  return static_cast<float>(__ellint(2, k, 0, phi));
}
template <class = void> long double ellint_2l(long double k, long double phi) {
  return static_cast<long double>(__ellint(2, k, 0, phi));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type ellint_2(T k, U phi) {
  return static_cast<typename __gnu_cxx::__promote_2<T, U>::__type>(
      __ellint(2, k, 0, phi));
}
template <class = void> float ellint_3f(float k, float nu, float phi) {
  return static_cast<float>(__ellint(3, k, nu, phi));
}
template <class = void>
long double ellint_3l(long double k, long double nu, long double phi) {
  return static_cast<long double>(__ellint(3, k, nu, phi));
}
template <class T, class U, class V>
typename __gnu_cxx::__promote_3<T, U, V>::__type ellint_3(T k, U nu, V phi) {
  return static_cast<typename __gnu_cxx::__promote_3<T, U, V>::__type>(
      __ellint(3, k, nu, phi));
}
template <class = void> float expintf(float x) {
  return static_cast<float>(__expint(x));
}
template <class = void> long double expintl(long double x) {
  return static_cast<long double>(__expint(x));
}
template <class T> typename __gnu_cxx::__promote<T>::__type expint(T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(__expint(x));
}
template <class = void> float hermitef(unsigned n, float x) {
  return static_cast<float>(__hermite(n, x));
}
template <class = void> long double hermitel(unsigned n, long double x) {
  return static_cast<long double>(__hermite(n, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type hermite(unsigned n, T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(__hermite(n, x));
}
template <class = void> float laguerref(unsigned n, float x) {
  return static_cast<float>(__assoc_laguerre(n, 0, x));
}
template <class = void> long double laguerrel(unsigned n, long double x) {
  return static_cast<long double>(__assoc_laguerre(n, 0, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type laguerre(unsigned n, T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __assoc_laguerre(n, 0, x));
}
template <class = void> float legendref(unsigned l, float x) {
  return static_cast<float>(__assoc_legendre(l, 0, x));
}
template <class = void> long double legendrel(unsigned l, long double x) {
  return static_cast<long double>(__assoc_legendre(l, 0, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type legendre(unsigned l, T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __assoc_legendre(l, 0, x));
}
template <class = void> float riemann_zetaf(float s) {
  return static_cast<float>(__riemann_zeta(s));
}
template <class = void> long double riemann_zetal(long double s) {
  return static_cast<long double>(__riemann_zeta(s));
}
template <class T> typename __gnu_cxx::__promote<T>::__type riemann_zeta(T s) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __riemann_zeta(s));
}
template <class = void> float sph_besself(unsigned n, float x) {
  return static_cast<float>(__sph_bessel(n, x));
}
template <class = void> long double sph_bessell(unsigned n, long double x) {
  return static_cast<long double>(__sph_bessel(n, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type sph_bessel(unsigned n, T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __sph_bessel(n, x));
}
template <class = void>
float sph_legendref(unsigned l, unsigned m, float theta) {
  return static_cast<float>(__sph_legendre(l, m, theta));
}
template <class = void>
long double sph_legendrel(unsigned l, unsigned m, long double theta) {
  return static_cast<long double>(__sph_legendre(l, m, theta));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type sph_legendre(unsigned l, unsigned m,
                                                      T theta) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __sph_legendre(l, m, theta));
}
template <class = void> float sph_neumannf(unsigned n, float x) {
  return static_cast<float>(__sph_neumann(n, x));
}
template <class = void> long double sph_neumannl(unsigned n, long double x) {
  return static_cast<long double>(__sph_neumann(n, x));
}
template <class T>
typename __gnu_cxx::__promote<T>::__type sph_neumann(unsigned n, T x) {
  return static_cast<typename __gnu_cxx::__promote<T>::__type>(
      __sph_neumann(n, x));
}

// [c.math.lerp]
template <class R> R linear_interpolation(R a, R b, R t) {
  if ((a <= 0 && b >= 0) || (a >= 0 && b <= 0)) {
    return t * b + (1 - t) * a;
  }
  if (t == 1) {
    return b;
  }
  const R x = a + t * (b - a);
  if ((t > 1) == (b > a)) {
    return b < x ? x : b;
  }
  return b > x ? x : b;
}
template <class = void> float lerp(float a, float b, float t) {
  return linear_interpolation(a, b, t);
}
template <class = void> double lerp(double a, double b, double t) {
  return linear_interpolation(a, b, t);
}
template <class = void>
long double lerp(long double a, long double b, long double t) {
  return linear_interpolation(a, b, t);
}
template <class T, class U, class V>
typename __gnu_cxx::__promote_3<T, U, V>::__type lerp(T a, U b, V t) {
  typedef typename __gnu_cxx::__promote_3<T, U, V>::__type R;
  return linear_interpolation(static_cast<R>(a), static_cast<R>(b),
                              static_cast<R>(t));
}

#if __cplusplus >= 201703L
// [c.math.hypot3], scaled by the largest operand.
template <class = void> float hypot(float x, float y, float z) {
  const float a = std::fabs(x);
  const float b = std::fabs(y);
  const float c = std::fabs(z);
  const float scale = a < b ? (b < c ? c : b) : (a < c ? c : a);
  if (scale == 0) {
    return 0;
  }
  return scale * std::sqrt(a / scale * (a / scale) + b / scale * (b / scale) +
                           c / scale * (c / scale));
}
template <class = void> double hypot(double x, double y, double z) {
  const double a = std::fabs(x);
  const double b = std::fabs(y);
  const double c = std::fabs(z);
  const double scale = a < b ? (b < c ? c : b) : (a < c ? c : a);
  if (scale == 0) {
    return 0;
  }
  return scale * std::sqrt(a / scale * (a / scale) + b / scale * (b / scale) +
                           c / scale * (c / scale));
}
template <class = void>
long double hypot(long double x, long double y, long double z) {
  const long double a = std::fabs(x);
  const long double b = std::fabs(y);
  const long double c = std::fabs(z);
  const long double scale = a < b ? (b < c ? c : b) : (a < c ? c : a);
  if (scale == 0) {
    return 0;
  }
  return scale * std::sqrt(a / scale * (a / scale) + b / scale * (b / scale) +
                           c / scale * (c / scale));
}
template <class T, class U, class V>
typename __gnu_cxx::__promote_3<T, U, V>::__type hypot(T x, U y, V z) {
  typedef typename __gnu_cxx::__promote_3<T, U, V>::__type R;
  return std::hypot(static_cast<R>(x), static_cast<R>(y), static_cast<R>(z));
}
#endif
#endif
