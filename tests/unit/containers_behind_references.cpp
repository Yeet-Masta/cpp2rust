// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Elements of containers that members refer to.

#include <cstdio>
#include <map>
#include <string>
#include <vector>
struct In {
  const std::string &s;
  const std::vector<int> &v;
  std::map<std::string, int> &m;
  std::string *p;
  std::string **pp;
  std::vector<int> (&arr)[2];
  struct Sub {
    std::vector<int> &w;
  } sub;
  char at(size_t i) const { return s[i]; }
  int sum() {
    int t = 0;
    for (size_t i = 0; i < v.size(); ++i)
      t += v[i] + sub.w[i];
    for (int x : v)
      t += x;
    sub.w[0]++;
    m["k"] += t;
    arr[1][0] = 4;
    return t + (*p)[0] + (**pp)[1] + arr[1][0];
  }
};
struct Holder {
  In *in;
  In &ref;
  char f() { return in->s[0] + ref.s[1]; }
};
int main() {
  std::string s = "abc", *p = &s;
  std::vector<int> v{1, 2}, w{5, 6}, a[2] = {{1}, {2}};
  std::map<std::string, int> m;
  In in{s, v, m, p, &p, a, {w}};
  Holder h{&in, in};
  printf("%c %d %d %d %d\n", in.at(1), in.sum(), h.f(), m["k"], w[0]);
  auto f = [&r = in.s, &in](int i) { return r[i] + in.v[0]; };
  printf("%d\n", f(2));
}
