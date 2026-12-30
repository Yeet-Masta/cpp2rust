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
