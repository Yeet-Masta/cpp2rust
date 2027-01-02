// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The assigned value is evaluated before the object that is assigned.

#include <cstdio>
#include <map>
#include <string>
#include <vector>

struct Q {
  int v[4] = {};
  int *p = v;
  int &at(int i) { return v[i]; }
};
static int n = 0;
static int next() { return ++n; }
int main() {
  std::vector<int> v(4);
  int i = 0;
  v[i++] += i;
  printf("%d %d\n", v[0], i);
  v[i++] -= i;
  printf("%d %d\n", v[1], i);
  v[i++] |= i;
  printf("%d %d\n", v[2], i);
  int a[4]{};
  i = 0;
  a[i++] += i;
  printf("%d %d\n", a[0], i);
  a[i++] = i;
  printf("%d %d\n", a[1], i);
  int *p = a;
  *p++ += *p;
  printf("%d %ld\n", a[0], (long)(p - a));
  *p++ = (long)(p - a);
  printf("%d\n", a[1]);
  Q q;
  i = 1;
  q.v[i++] += i;
  printf("%d\n", q.v[1]);
  q.at(i++) += i;
  printf("%d %d\n", q.v[2], i);
  q.p[i++] = i;
  printf("%d\n", q.v[3]);
  std::map<int, int> m;
  m[next()] += next();
  for (auto &[k, x] : m)
    printf("%d:%d ", k, x);
  printf("\n");
  m[next()] = next();
  for (auto &[k, x] : m)
    printf("%d:%d ", k, x);
  printf("\n");
  std::vector<std::string> s(3);
  i = 0;
  s[i++] = std::to_string(i);
  s[i++] += std::to_string(i);
  printf("%s %s\n", s[0].c_str(), s[1].c_str());
  double d[3]{};
  i = 0;
  d[i++] += i + 0.5;
  printf("%g\n", d[0]);
  v[next() % 4] <<= next() % 3;
  printf("%d\n", n);
  v.at(i++) ^= i;
  printf("%d\n", v[1]);
  v[i++]++;
  printf("%d %d\n", v[2], i);
}
