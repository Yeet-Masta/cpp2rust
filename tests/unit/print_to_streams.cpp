// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::println to streams, and views of ranges.
#include <iostream>
#include <print>
#include <spanstream>
#include <sstream>
#include <string_view>
#include <vector>
int main() {
  char buf[16];
  std::spanstream os(buf);
  std::println(os);
  std::println(os, "{}-{}", 1, "x");
  std::string_view txt(os.span());
  std::cout << txt.size() << txt;
  std::vector<char> v{'a', 'b'};
  std::cout << std::string_view(v) << '\n';
  std::stringstream in(std::ios::in);
  std::println(in);
  std::cout << in.bad() << '\n';
}
