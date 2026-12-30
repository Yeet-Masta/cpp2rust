// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <cmath> for operands of different types, or of integers;
// see rules/algorithm/library.h.
#include <cmath>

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
typename __gnu_cxx::__promote_2<T, U>::__type hypot(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::hypot(static_cast<R>(x), static_cast<R>(y));
}
template <class T, class U>
typename __gnu_cxx::__promote_2<T, U>::__type pow(T x, U y) {
  typedef typename __gnu_cxx::__promote_2<T, U>::__type R;
  return std::pow(static_cast<R>(x), static_cast<R>(y));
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
exp(T x) {
  return std::exp(static_cast<double>(x));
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
typename __gnu_cxx::__enable_if<std::__is_integer<T>::__value, double>::__type
ldexp(T x, int n) {
  return std::ldexp(static_cast<double>(x), n);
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
