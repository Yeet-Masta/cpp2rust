// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <iostream>
std::nullptr_t f() {
  std::cout << "f";
  return nullptr;
}
template <class T> bool isnull(T p) { return p == nullptr; }
int main() {
  std::nullptr_t n;
  int x;
  int *q = &x;
  std::cout << (nullptr == nullptr) << (n == nullptr) << (nullptr != n)
            << (f() == nullptr) << isnull(nullptr) << isnull(q) << (f() == n)
            << (f() != f()) << !f() << (n ? 1 : 0) << '\n';
}
