// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Explicit specializations of members of a class template.
#include <cstdio>
#include <cstring>
template <class T> struct Arr {
  T *p;
  unsigned n;
  bool operator==(const Arr &o) const;
  int cmp(const Arr &o) const { return (int)n - (int)o.n; }
  int kind() const;
};
template <class T> inline bool Arr<T>::operator==(const Arr<T> &o) const {
  if (n != o.n)
    return false;
  for (unsigned i = 0; i < n; i++)
    if (!(p[i] == o.p[i]))
      return false;
  return true;
}
template <class T> int Arr<T>::kind() const { return 0; }
template <>
inline bool Arr<const char>::operator==(const Arr<const char> &o) const {
  return n == o.n && !std::memcmp(p, o.p, n);
}
template <> int Arr<const char>::kind() const { return 1; }
int main() {
  Arr<const char> a{"abc", 3}, b{"abd", 3};
  int x[] = {1, 2}, y[] = {1, 2};
  Arr<int> c{x, 2}, d{y, 2};
  std::printf("%d %d %d %d %d %d\n", a == a, a == b, c == d, a.kind(), c.kind(),
              a.cmp(b));
}
