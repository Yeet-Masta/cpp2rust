// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstdlib>
#include <list>
#include <set>
#define UNREACHABLE() (abort())
#define CHECK(c)                                                               \
  do {                                                                         \
    if (!(c))                                                                  \
      UNREACHABLE();                                                           \
  } while (false)
struct Conv {
  int base;
  template <class T> T to(const char *s, int n) const;
  double a(const char *s, int n) const { return to<double>(s, n); }
};
template <class T> T Conv::to(const char *s, int n) const {
  T r = 0;
  for (int i = 0; i < n; ++i)
    r = r * base + (s[i] - '0');
  return r;
}
template double Conv::to<double>(const char *s, int n) const;
template float Conv::to<float>(const char *s, int n) const;
static int pick(int x) {
  switch (x) {
  case 1:
    return 5;
  default:
    UNREACHABLE();
    return 0;
  }
}
int main() {
  Conv c{10};
  CHECK(c.a("125", 3) == 125);
  std::printf("%g %g %d\n", c.a("125", 3), c.to<float>("40", 2), pick(1));
  (void)(c.base > 3 ? (void)0 : (abort()));
  (std::puts("x"));
  std::list<long long> l{3, 1};
  l.sort();
  std::list<long long>::reverse_iterator r;
  std::list<long long>::iterator it;
  it = l.begin();
  r = l.rbegin();
  std::printf("%lld %lld\n", *it, *r);
}
