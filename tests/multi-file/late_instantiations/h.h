// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once
#include <list>
struct Conv {
  int base;
  template <class T> T to(const char *s) const;
  template <class T> T half(T x) const;
  double a() const;
};
struct Sweep {
  std::list<long long> maxima;
  int run();
};
