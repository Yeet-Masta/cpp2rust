// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c++26
#include <array>
#include <cstdio>
#include <map>
#include <string>
#include <tuple>
#include <utility>
template <class... Ts> auto first(Ts... ts) { return ts...[0]; }
template <class... Ts> using last_t = Ts...[sizeof...(Ts) - 1];
struct triple {
  int a;
  int b;
  int c;
};
template <class T> int sum_all(T t) {
  auto [... xs] = t;
  return (xs + ...);
}
void old_api(int) = delete ("use new_api");
struct point {
  int x, y;
};
consteval int cube(int n) { return n * n * n; }
constexpr int checked(int n) {
  static_assert(sizeof(n) == 4, "int "
                                "size");
  return n;
}
struct any_kind {
  template <class... A> int operator[](A... a) const { return (a * ... * 1); }
};
enum class color { red, green };
template <class T>
concept small = sizeof(T) <= 4;
template <template <class> concept C, class T> constexpr bool holds = C<T>;
int main() {
  std::printf("%d %g\n", first(3, 2.5, 'x'), last_t<int, char, double>{1.5});
  std::printf("%d\n", sum_all(triple{1, 2, 3}));
  auto [x, _] = point{4, 5};
  auto [_, y] = point{6, 7};
  std::printf("%d %d\n", x, y);
  if (auto [ok, value] = std::pair{true, 9}; ok)
    std::printf("%d\n", value);
  std::printf("%d %d\n", cube(3), checked(8));
  std::printf("%d\n", any_kind{}[2, 3, 4]);
  constexpr auto [p, q] = point{10, 20};
  std::printf("%d %d\n", p, q);
  static constexpr unsigned char data[] = {
#embed __FILE__ limit(4)
  };
  std::printf("%zu %c\n", sizeof data, data[0]);
  for (int i = 0; auto c : std::string{"abc"})
    std::printf("%d%c ", i++, c);
  std::puts("");
  std::map<std::string, int> m{{"k", 1}};
  if (auto it = m.find("k"); it != m.end())
    std::printf("%s\n", it->first.c_str());
}
