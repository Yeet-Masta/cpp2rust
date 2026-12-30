// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <limits>

template <typename T1> T1 f1() { return std::numeric_limits<T1>::max(); }

template <typename T1> T1 f2() { return std::numeric_limits<T1>::min(); }

bool f3() { return std::numeric_limits<bool>::max(); }

bool f4() { return std::numeric_limits<bool>::min(); }

// The least positive normal numbers.

float f5() { return std::numeric_limits<float>::min(); }

double f6() { return std::numeric_limits<double>::min(); }

long double f7() { return std::numeric_limits<long double>::min(); }
