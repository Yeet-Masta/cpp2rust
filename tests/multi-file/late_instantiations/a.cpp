// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>

#include "h.h"
int main() {
  Conv c{10};
  std::printf("%g %g %g\n", c.to<double>("3"), (double)c.to<float>("4"), c.a());
  Sweep s;
  s.maxima.push_back(4);
  s.maxima.push_back(2);
  std::printf("%d\n", s.run());
}
