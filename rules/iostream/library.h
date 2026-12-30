// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// See rules/algorithm/library.h.
#include <istream>
#include <ostream>

// The manipulators of the program, as those of the standard have rules.
template <class C, class T>
std::basic_ostream<C, T> &basic_ostream_operator_LessLess(
    std::basic_ostream<C, T> &self,
    std::basic_ostream<C, T> &(*f)(std::basic_ostream<C, T> &)) {
  return f(self);
}

template <class C, class T>
std::basic_istream<C, T> &basic_istream_operator_GreaterGreater(
    std::basic_istream<C, T> &self,
    std::basic_istream<C, T> &(*f)(std::basic_istream<C, T> &)) {
  return f(self);
}
