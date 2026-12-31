// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <optional>
#include <string>
struct Id {
  int v;
  bool operator==(const Id &o) const { return v == o.v; }
  bool operator<(const Id &o) const { return v < o.v; }
};
int main() {
  std::optional<Id> a = Id{1}, b;
  std::cout << (a == Id{1}) << (Id{2} == a) << (b < a) << (a == b)
            << (nullptr == nullptr) << (std::nullopt == b)
            << (std::nullopt != a) << (std::nullopt < a) << (a > std::nullopt)
            << '\n';
  std::map<std::optional<int>, std::string> m{{1, "one"},
                                              {std::nullopt, "none"}};
  for (auto &[k, v] : m)
    std::cout << k.value_or(-1) << v;
  std::optional<std::string> s;
  std::cout << (s >= "a") << (s != "a") << (s <= std::string("b")) << '\n';
  s = std::optional<const char *>("conv");
  std::cout << *s << (s > "a") << '\n';
}
