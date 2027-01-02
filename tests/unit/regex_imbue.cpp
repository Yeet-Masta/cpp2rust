// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The locale of a regular expression.
#include <iostream>
#include <locale>
#include <regex>
int main() {
  std::regex re("a+");
  std::locale old = re.imbue(std::locale::classic());
  std::cout << (old == std::locale()) << (re.getloc() == std::locale::classic())
            << '\n';
  re.assign("b+");
  std::cout << std::regex_match("bbb", re) << std::regex_match("aaa", re)
            << '\n';
  std::regex_traits<wchar_t> t;
  t.imbue(std::locale());
  std::cout << (t.getloc() == std::locale()) << '\n';
}
