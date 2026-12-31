// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Definitions of the functions of <cstddef> that have no translation rule. See
// rules/algorithm/library.h.
#include <cstddef>

#if __cplusplus >= 201703L
template <class IntType> constexpr IntType to_integer(std::byte b) noexcept {
  return static_cast<IntType>(b);
}
#endif
