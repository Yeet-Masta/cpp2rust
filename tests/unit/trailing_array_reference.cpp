// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to the elements of an array at the end of an object that is
// longer.

#include <cstdio>
#include <cstdlib>
#include <new>
struct Un {
  int len;
  int items[1];
  const int &at(unsigned i) const { return items[i]; }
  int &at(unsigned i) { return items[i]; }
};
int twice(const int &x) { return 2 * x; }
struct Big {
  Un u;
  int more[3];
};
int main() {
  Un *u = (Un *)std::malloc(sizeof(Un) + 3 * sizeof(int));
  u->len = 4;
  for (int i = 0; i < 4; i++)
    u->at(i) = 10 * i;
  const Un *c = u;
  int s = 0;
  for (int i = 0; i < c->len; i++) {
    const int &r = c->items[i];
    s += r + twice(c->items[i]) + c->at(i);
  }
  std::printf("%d\n", s);
  std::free(u);
}
