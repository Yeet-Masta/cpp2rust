// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "h.h"
template <class T> T Conv::half(T x) const { return x / 2; }
template <> double Conv::to<double>(const char *s) const {
  return half<double>(s[0] - '0') * base;
}
template <> float Conv::to<float>(const char *s) const {
  return (s[0] - '0') * 2.0f;
}
double Conv::a() const { return half<int>(9); }
int Sweep::run() {
  std::list<long long>::const_iterator it;
  std::list<long long>::const_reverse_iterator r;
  maxima.sort();
  it = maxima.begin();
  r = maxima.rbegin();
  return *it * 10 + *r;
}
