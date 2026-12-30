// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cfloat>
#include <climits>
#include <cstdio>
#include <limits>
#include <type_traits>
template <class T> void show() {
  typedef std::numeric_limits<T> L;
  printf("%.17g %.17g %.17g %.17g %.17g %.17g\n", (double)L::min(),
         (double)L::max(), (double)L::lowest(), (double)L::epsilon(),
         (double)L::infinity(), (double)L::denorm_min());
  printf("%d %d %d %d %d %d %d\n", L::digits, L::digits10, L::max_digits10,
         L::is_signed, L::is_integer, L::has_infinity, L::max_exponent);
}
int main() {
  show<double>();
  show<float>();
  show<int>();
  show<unsigned char>();
  show<long long>();
  show<char>();
  show<bool>();
  double q = std::numeric_limits<double>::quiet_NaN();
  printf("%d %g %g %d\n", q != q, DBL_EPSILON, FLT_MAX, INT_MIN);
  constexpr bool b = std::is_same_v<int, int>;
  printf("%d\n", b);
}
