// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References and pointers to arrays of unknown bound.
#include <iostream>
int sum(const int (&a)[]) { return a[0] + a[1]; }
int first(int (*p)[]) { return (*p)[0]; }
int rvalue(int (&&a)[]) { return a[1]; }
extern int table[];
int main() {
  int a[] = {1, 2, 3};
  std::cout << sum(a) << first(&a) << sum({4, 5}) << rvalue({6, 7})
            << sum(table) << '\n';
  int (&r)[] = a;
  r[2] = 9;
  const int (&s)[] = a;
  std::cout << a[2] << s[2] << '\n';
}
int table[] = {10, 20};
