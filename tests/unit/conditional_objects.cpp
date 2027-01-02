// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects as the condition of ?:.
#include <cstdarg>
#include <cstdio>
#include <string>
#include <vector>
int evals = 0;
struct Str {
  std::string s;
  Str(const char *p) : s(p) {}
  explicit operator bool() const { return !s.empty(); }
};
Str get(const char *p) {
  ++evals;
  return Str(p);
}
Str &ref(Str &s) {
  ++evals;
  return s;
}
const char *env(const char *d) {
  ++evals;
  return *d ? d : nullptr;
}
int num(int n) {
  ++evals;
  return n;
}
int main() {
  Str a("a"), e("");
  Str r = get("x") ?: get("y");
  printf("%s %d\n", r.s.c_str(), evals);
  r = get("") ?: get("y");
  printf("%s %d\n", r.s.c_str(), evals);
  Str &l = ref(e) ?: ref(a);
  l.s += "!";
  printf("%s %d\n", a.s.c_str(), evals);
  (ref(a) ?: ref(e)).s = "set";
  printf("%s %d\n", a.s.c_str(), evals);
  printf("%s %s\n", env("home") ?: "none", env("") ?: "none");
  printf("%d %d %d\n", num(0) ?: 5, num(3) ?: 5, evals);
  const Str &c = ref(e) ?: get("temp");
  printf("%s\n", c.s.c_str());
  std::vector<int> v{1, 2};
  int *p = nullptr;
  printf("%d\n", *(p ?: &v[1]));
}
