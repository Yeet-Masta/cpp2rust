// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Enumerators of the standard library whose address is taken.
#include <cstdio>
#include <limits>
struct A {
  int key;
  A(int i = 0) : key(i) {}
};
int main() {
  std::numeric_limits<A> obj;
  printf("%d %d %d\n", obj.is_specialized, obj.has_denorm, obj.round_style);
  const std::float_denorm_style *q = &std::numeric_limits<A>::has_denorm;
  printf("%d %d\n", *q, std::numeric_limits<A>::max().key);
}
