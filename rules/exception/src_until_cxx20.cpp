// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <exception>

bool f40(const std::exception_ptr &a0, const std::exception_ptr &a1) {
  return a0 != a1;
}

// Of the specifications of exceptions that C++17 removed.

std::unexpected_handler f42(std::unexpected_handler a0) {
  return std::set_unexpected(a0);
}

std::unexpected_handler f43() { return std::get_unexpected(); }

void f44() { return std::unexpected(); }
