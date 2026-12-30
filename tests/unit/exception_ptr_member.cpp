// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <exception>
#include <utility>
struct B {
  std::exception_ptr e;
  int x = 1;
};
int main() {
  B b;
  try {
    throw 3;
  } catch (...) {
    b.e = std::current_exception();
  }
  B c = b;
  B d = std::move(c);
  b = d;
  try {
    std::rethrow_exception(b.e);
  } catch (int i) {
    printf("%d %d %d\n", i, c.e == nullptr, d.e == b.e);
  }
}
