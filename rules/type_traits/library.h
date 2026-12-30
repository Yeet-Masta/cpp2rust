// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members of std::integral_constant; see rules/algorithm/library.h.
#include <type_traits>

template <class T, T V>
constexpr T
integral_constant_operator_Call(const std::integral_constant<T, V> &) noexcept {
  return V;
}
template <class T, T V>
constexpr T
integral_constant_convert(const std::integral_constant<T, V> &) noexcept {
  return V;
}
