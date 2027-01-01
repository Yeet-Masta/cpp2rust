// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The members of nested classes are defined in another file than the first one
// that includes the classes.
#include <cstdio>

#include "outer.h"

int main() {
  Outer outer;
  {
    Outer::Lock lock = outer.lock();
    std::printf("%d\n", outer.count);
  }
  Outer::Adder adder(3);
  Outer::Visitor &visitor = adder;
  std::printf("%d %d\n", outer.count, visitor.visit(4));
}
