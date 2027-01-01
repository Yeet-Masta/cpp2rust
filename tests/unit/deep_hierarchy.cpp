// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// An index sequence that is made by inheritance, whose classes are nested more
// deeply than the compiler follows by default.
#include <array>
#include <cstdio>
template <int... Is> struct sequence {};
template <int N, int... Is>
struct make_sequence : make_sequence<N - 1, N - 1, Is...> {};
template <int... Is> struct make_sequence<0, Is...> : sequence<Is...> {};
template <int... Is>
constexpr std::array<int, sizeof...(Is)> squares(sequence<Is...>) {
  return {(Is * Is)...};
}
constexpr auto kSquares = squares(make_sequence<100>{});
int main() {
  int sum = 0;
  for (int s : kSquares)
    sum += s;
  std::printf("%d %zu %d\n", kSquares[99], kSquares.size(), sum);
}
