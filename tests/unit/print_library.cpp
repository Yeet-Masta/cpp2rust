// ADDITIONAL_COMPILE_FLAGS: -std=c++23

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <format>
#include <iostream>
#include <memory>
#include <print>
#include <sstream>
#include <string>
struct Box {
  int v;
};
template <class CharT>
struct std::formatter<Box, CharT> : std::formatter<int, CharT> {
  template <class Ctx> auto format(const Box &b, Ctx &c) const {
    return std::formatter<int, CharT>::format(b.v * 2, c);
  }
};
template <class T>
  requires std::formattable<T, char>
std::string show(const T &t) {
  return std::format("<{}>", t);
}
struct No {};
int main() {
  std::print("a {} b\n", 1);
  std::println("{:>4}|{}", 2, "x");
  std::println();
  std::print(stdout, "{}\n", 3.5);
  std::println(stderr, "err {}", 1);
  std::print(std::cout, "{} {}\n", Box{21}, 'c');
  std::println(std::cout, "{:x}", 255);
  std::println(std::cout);
  std::ostringstream os;
  std::print(os, "{:05}", 42);
  std::cout << os.str() << "\n" << show(5) << show(Box{4}) << "\n";
  std::vprint_unicode("{}\n", std::make_format_args("vp"));
  int i = 9;
  std::vprint_unicode(std::cout, "{}\n", std::make_format_args(i));
  std::cout
      << std::formattable<
             No,
             char> << std::formattable<int, char> << std::formattable<Box, wchar_t> << std::endl;
  try {
    std::string f = "{:d}";
    std::string s = "x";
    std::cout << std::vformat(f, std::make_format_args(s));
  } catch (std::exception &e) {
    std::cout << e.what() << "\n";
  }
}
