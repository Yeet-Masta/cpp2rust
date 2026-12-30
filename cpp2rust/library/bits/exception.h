// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [exception].
#ifndef __EXCEPTION_H
#define __EXCEPTION_H 1

#include <bits/c++config.h>

// Not a system header, even if one includes it.
# 13 "bits/exception.h"
namespace std {
class exception {
public:
  exception() noexcept {}
  exception(const exception &) = default;
  exception &operator=(const exception &) = default;
  virtual ~exception() noexcept {}
  virtual const char *what() const noexcept { return "std::exception"; }
};
} // namespace std
#endif
