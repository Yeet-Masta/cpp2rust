// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <functional>
#include <iostream>
#include <string>
#include <string_view>
#include <unordered_map>
#include <unordered_set>

struct Hash {
  using is_transparent = void;
  size_t operator()(std::string_view s) const {
    return std::hash<std::string_view>()(s);
  }
};

int main() {
  using namespace std::literals;
  std::unordered_set<std::string, Hash, std::equal_to<>> words{"a", "bc"};
  std::cout << words.contains("bc"sv) << words.contains("c"sv)
            << words.count("a") << (words.find("d"sv) == words.end()) << '\n';

  std::unordered_map<std::string, int, Hash, std::equal_to<>> map{{"x", 1}};
  map.find("x"sv)->second = 5;
  const auto &same = map;
  std::cout << same.find("x"sv)->second << same.count("y"sv) << '\n';

  std::unordered_multimap<std::string, int, Hash, std::equal_to<>> many{
      {"k", 1}, {"k", 2}, {"l", 4}};
  int sum = 0;
  auto [first, last] = many.equal_range("k"sv);
  for (auto it = first; it != last; ++it) {
    sum += it->second;
  }
  std::cout << sum << many.count("k"sv) << '\n';
}
