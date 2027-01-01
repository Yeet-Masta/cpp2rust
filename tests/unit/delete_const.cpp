// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <set>
#include <string>
#include <vector>
struct T {
  int i;
  ~T() { std::printf("~%d\n", i); }
};
typedef std::set<int> Set;
int main() {
  const Set *s = new Set{1, 2};
  std::printf("%zu\n", s->size());
  delete s;
  const T *t = new T{3};
  delete t;
  T *const u = new T{4};
  delete u;
  const std::vector<std::string> *v = new std::vector<std::string>{"a"};
  delete v;
  const std::string *w = new std::string("b");
  delete w;
  const T *a = new T[2]{{5}, {6}};
  delete[] a;
  Set *added = new Set;
  added->insert(1);
  const Set *c = added;
  for (int x : *c)
    std::printf("%d\n", x);
  delete c;
}
