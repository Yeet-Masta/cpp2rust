// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
struct P {
  int x, y;
};
std::ostream &operator<<(std::ostream &o, const P &p) {
  return o << "(" << p.x << "," << p.y << ")";
}
std::istream &operator>>(std::istream &i, P &p) { return i >> p.x >> p.y; }
std::ostream &tab(std::ostream &o) { return o << "\t"; }
int main() {
  std::stringstream s;
  s << P{1, 2} << tab << std::setw(5) << std::setfill('0') << 42 << std::hex
    << 255;
  std::cout << s.str() << std::endl;
  std::istringstream i("3 4 x");
  P p;
  i >> p;
  std::string r;
  i >> r;
  std::cout << p << r << std::boolalpha << true << '\n';
  int bad;
  if (!(i >> bad))
    std::cout << "eof\n";
  std::string line;
  std::istringstream l("a\nb");
  while (std::getline(l, line))
    std::cout << line << ";";
  std::cout << std::fixed << std::setprecision(2) << 1.5 << "\n";
}
