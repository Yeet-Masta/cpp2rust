// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conversions of paths, sentinels of iterators, and errors of stream words.
#include <cassert>
#include <filesystem>
#include <iostream>
#include <iterator>
#include <regex>
#include <type_traits>
namespace fs = std::filesystem;
static_assert(std::is_nothrow_copy_constructible_v<fs::filesystem_error>);
int main() {
  fs::path p("//a///b/");
  assert(p.generic_string() == "/a/b/");
  assert(p.generic_u32string() == U"/a/b/");
  assert(p.string<wchar_t>() == L"//a///b/");
  assert(p.string<char>() == p.string());
  assert(p.generic_string<char16_t>() == u"/a/b/");
  try {
    fs::path("\xf0\x9d").u16string();
    assert(false);
  } catch (const fs::filesystem_error &e) {
    std::cout << e.what() << '\n';
  }
  fs::directory_iterator it;
  assert(it == std::default_sentinel);
  std::string s = "ab cd ef";
  std::regex word("[a-z]+");
  int n = 0;
  for (std::sregex_iterator i(s.begin(), s.end(), word);
       i != std::default_sentinel; ++i)
    ++n;
  std::cout << n << '\n';
  std::ios_base &b = std::cout;
  b.iword(-1);
  std::cout.clear();
  std::cout << "end\n";
}
