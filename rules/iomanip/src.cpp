// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iomanip>
#include <iostream>

using t1 = decltype(std::setw(0));
using t2 = decltype(std::setprecision(0));
using t3 = decltype(std::setfill(' '));

auto f1(int a0) -> decltype(std::setw(a0)) { return std::setw(a0); }

auto f2(int a0) -> decltype(std::setprecision(a0)) {
  return std::setprecision(a0);
}

auto f3(char a0) -> decltype(std::setfill(a0)) { return std::setfill(a0); }

std::ostream &f4(std::ostream &a0, decltype(std::setw(0)) a1) {
  return a0 << a1;
}

std::ostream &f5(std::ostream &a0, decltype(std::setprecision(0)) a1) {
  return a0 << a1;
}

std::ostream &f6(std::ostream &a0, decltype(std::setfill(' ')) a1) {
  return a0 << a1;
}

std::istream &f7(std::istream &a0, decltype(std::setw(0)) a1) {
  return a0 >> a1;
}
