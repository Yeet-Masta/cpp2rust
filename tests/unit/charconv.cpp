// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cfloat>
#include <charconv>
#include <climits>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <initializer_list>
template <class T> void i(T v, int b = 10) {
  char s[80];
  auto r = std::to_chars(s, s + 80, v, b);
  printf("%.*s ", (int)(r.ptr - s), s);
}
template <class T> void f(T v) {
  char s[500];
  auto r = std::to_chars(s, s + 500, v);
  *r.ptr = 0;
  printf("%s ", s);
  for (auto m : {std::chars_format::scientific, std::chars_format::fixed,
                 std::chars_format::general, std::chars_format::hex}) {
    r = std::to_chars(s, s + 500, v, m);
    *r.ptr = 0;
    printf("%s ", s);
    r = std::to_chars(s, s + 500, v, m, 3);
    *r.ptr = 0;
    printf("%s ", s);
  }
  puts("");
}
template <class T> void pi(const char *t, int b = 10) {
  T v = 42;
  auto r = std::from_chars(t, t + strlen(t), v, b);
  printf("%lld,%d,%d ", (long long)v, (int)(r.ptr - t), (int)r.ec);
}
void pf(const char *t, std::chars_format m = std::chars_format::general) {
  double v = 42;
  auto r = std::from_chars(t, t + strlen(t), v, m);
  printf("%g,%d,%d ", v, (int)(r.ptr - t), (int)r.ec);
}
int main() {
  i(0);
  i(-123);
  i(255, 16);
  i(INT_MIN);
  i(INT_MIN, 2);
  i(LLONG_MIN);
  i(ULLONG_MAX);
  i(ULLONG_MAX, 36);
  i((short)-5);
  i('a');
  puts("");
  char s[3];
  auto r = std::to_chars(s, s + 3, 1234);
  printf("%d %d\n", r.ec == std::errc::value_too_large, r.ptr == s + 3);
  for (double d : {0.0,
                   -0.0,
                   1.0,
                   0.1,
                   1.0 / 3,
                   3.14159,
                   1e22,
                   1e21,
                   123456789012345680000.0,
                   1e100,
                   1e-5,
                   0.0001,
                   0.00001234,
                   1234567.0,
                   100000.0,
                   1e5,
                   5e-324,
                   2.2250738585072014e-308,
                   DBL_MAX,
                   5.684341886080802e-14,
                   (double)INFINITY,
                   -(double)INFINITY,
                   (double)NAN,
                   9007199254740993.0,
                   0.5,
                   1.5e300})
    f(d);
  for (float x : {0.1f, 16777216.0f, 3.4028235e38f, 1e-45f, 0.3f, 1e10f, 7.0f})
    f(x);
  pi<int>("123abc");
  pi<int>("-77");
  pi<int>("+5");
  pi<int>("");
  pi<int>("99999999999");
  pi<unsigned>("-1");
  pi<int>("ff", 16);
  pi<int>("-7F", 16);
  pi<signed char>("-128");
  pi<signed char>("128");
  pi<unsigned char>("255");
  pi<long long>("-9223372036854775808");
  pi<int>("102", 2);
  puts("");
  pf("1.5");
  pf("1.5e3x");
  pf("-2.5e");
  pf("abc");
  pf(".5");
  pf("5.");
  pf("1e999");
  pf("1e-999");
  pf("inf");
  pf("-infinity");
  pf("nan");
  pf("1.8p3", std::chars_format::hex);
  pf("1.5e3", std::chars_format::fixed);
  pf("1.5", std::chars_format::scientific);
  pf("0x10");
  pf(" 1");
  puts("");
}
