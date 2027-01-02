// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Exceptions that are pointers, and arrays of unknown bound in classes.
#include <cstddef>
#include <iostream>
struct S {
  int n;
  int f() { return n; }
};
template <class P> void test(const char *name) {
  try {
    throw nullptr;
  } catch (P p) {
    std::cout << name << (p == nullptr) << '\n';
  }
}
int main() {
  test<int *>("int");
  test<const char *>("char");
  test<void *>("void");
  test<S *>("S");
  test<int S::*>("member");
  test<int (S::*)()>("method");
  test<int (*)(int)>("function");
  test<std::nullptr_t>("nullptr");
  try {
    throw nullptr;
  } catch (int) {
    std::cout << "int\n";
  } catch (const S *const &p) {
    std::cout << "reference" << !p << '\n';
  } catch (...) {
    std::cout << "any\n";
  }
  try {
    try {
      throw nullptr;
    } catch (S *) {
      throw;
    }
  } catch (std::nullptr_t) {
    std::cout << "rethrown\n";
  }
}
