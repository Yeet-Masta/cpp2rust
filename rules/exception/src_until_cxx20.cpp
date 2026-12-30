// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <exception>

bool f40(const std::exception_ptr &a0, const std::exception_ptr &a1) {
  return a0 != a1;
}
