// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Template parameters of class type, like those of fixed strings.
#include <algorithm>
#include <cstdio>
#include <string_view>
template <std::size_t N> struct Fixed {
  char text[N]{};
  constexpr Fixed(const char (&s)[N]) { std::copy_n(s, N, text); }
  constexpr std::string_view view() const { return {text, N - 1}; }
};
template <Fixed Name> struct Tag {
  static void print() { printf("%s %zu\n", Name.text, Name.view().size()); }
};
struct Point {
  int x, y;
  constexpr int sum() const { return x + y; }
  friend constexpr bool operator==(const Point &, const Point &) = default;
};
int total(const Point &p) { return p.x * p.y; }
template <Point P> int use() {
  Point copy = P;
  copy.x += 1;
  const Point *address = &P;
  return copy.x + P.sum() + total(P) + (address == &P);
}
template <Fixed F> constexpr auto operator""_f() { return F; }
int main() {
  Tag<"hello">::print();
  Tag<"hi">::print();
  printf("%d %d\n", use<Point{1, 2}>(), use<Point{3, 4}>());
  auto f = "literal"_f;
  printf("%s\n", f.text);
}
