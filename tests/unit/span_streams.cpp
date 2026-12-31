// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Streams on an array.

#include <iomanip>
#include <iostream>
#include <locale>
#include <spanstream>
#include <sstream>
#include <string>
int main() {
  char b[16];
  std::ospanstream o(b);
  o << "ab" << 12;
  std::cout << std::string(o.span().begin(), o.span().end()) << o.span().size()
            << "\n";
  o << "0123456789abcdef";
  std::cout << o.good() << o.span().size() << "\n";
  std::ispanstream i(std::span<const char>("12 34", 5));
  int x, y;
  i >> x >> y;
  std::cout << x + y << i.eof() << "\n";
  std::ostringstream s(std::string("init"), std::ios::ate);
  s << "+";
  std::cout << s.view() << "\n";
  std::string m = std::move(s).str();
  std::cout << m << s.str().size() << "\n";
}
