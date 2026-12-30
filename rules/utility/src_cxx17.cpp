// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <type_traits>
#include <utility>

using t1 = std::in_place_t;
template <typename T1> using t2 = std::in_place_type_t<T1>;
template <std::size_t T1> using t3 = std::in_place_index_t<T1>;

template <typename T1> std::add_const_t<T1> &f7(T1 &a0) {
  return std::as_const(a0);
}

std::in_place_t f8() { return std::in_place; }

template <typename T1> std::in_place_type_t<T1> f9() {
  return std::in_place_type<T1>;
}

template <std::size_t T1> std::in_place_index_t<T1> f10() {
  return std::in_place_index<T1>;
}
