// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C++23
#include <cstdio>
#include <memory>
int open(int **out, int v) {
  *out = new int(v);
  return 0;
}
int change(int **p) {
  delete *p;
  *p = new int(9);
  return 0;
}
int main() {
#if __cplusplus > 202002L
  std::unique_ptr<int> u;
  open(std::out_ptr(u), 4);
  printf("%d\n", *u);
  change(std::inout_ptr(u));
  printf("%d\n", *u);
  std::shared_ptr<int> s;
  open(std::out_ptr(s,
                    [](int *p) {
                      puts("del");
                      delete p;
                    }),
       5);
  printf("%d\n", *s);
#endif
}
