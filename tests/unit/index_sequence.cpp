// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <cstdio>
#include <tuple>
#include <utility>
template <class T, std::size_t... I>
void pr(const T &t, std::index_sequence<I...>) {
  ((printf("%d ", std::get<I>(t))), ...);
}
template <int... N> int sum(std::integer_sequence<int, N...>) {
  return (N + ... + 0);
}
template <std::size_t... I>
constexpr std::array<int, sizeof...(I)> sq(std::index_sequence<I...>) {
  return {{int(I * I)...}};
}
int main() {
  auto t = std::make_tuple(1, 2, 3);
  pr(t, std::make_index_sequence<3>{});
  pr(t, std::index_sequence<2, 0>());
  printf("%d\n", sum(std::make_integer_sequence<int, 5>{}));
  auto a = sq(std::make_index_sequence<4>());
  printf("%d\n", a[3]);
  std::index_sequence_for<int, char> s;
  pr(t, s);
}
