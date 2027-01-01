// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>

#include "h.h"
int main() {
  Table t;
  t.add(3);
  t.add(4);
  std::printf("%d\n", t.sum());
  Edit e;
  e.remove(1, 2);
  e.remove(1, 2);
  e.move(4, 5);
  std::printf("%zu %d\n", e.gone.size(), e.moved[0].first);
  e.clear();
  std::printf("%zu\n", e.gone.size());
}
