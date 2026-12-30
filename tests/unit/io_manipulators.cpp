// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <ctime>
#include <functional>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>
int twice(int x) { return 2 * x; }
struct Tag {
  int v;
  int operator()(int x) const { return x + v; }
};
int main() {
  std::stringstream ss;
  std::string s = "a \"q\" \\ b", t;
  ss << std::quoted(s) << ' ' << std::quoted("lit")
     << std::quoted(std::string_view("v'w"), '\'');
  std::cout << ss.str() << '\n';
  ss >> std::quoted(t);
  std::cout << (s == t) << '\n';
  std::string word;
  std::istringstream in("  plain \"two words\" \"open");
  in >> std::quoted(word);
  std::cout << word << '|';
  in >> std::quoted(word);
  std::cout << word << '|';
  in >> std::quoted(word);
  std::cout << word << '|' << in.fail() << '\n';
  std::cout << std::setiosflags(std::ios::showbase | std::ios::uppercase)
            << std::setbase(16) << 255 << std::resetiosflags(std::ios::showbase)
            << ' ' << 255 << std::setbase(8) << ' ' << 8 << std::setbase(10)
            << ' ' << 8 << std::setw(6) << std::setfill('*') << 42
            << std::setprecision(3) << ' ' << 3.14159 << '\n';
  std::tm tm{};
  std::istringstream date("2024-03-05 17:08:09 Mar");
  date >> std::get_time(&tm, "%Y-%m-%d %H:%M:%S %b");
  std::cout << date.fail() << ' ' << tm.tm_year << ' ' << tm.tm_mon << ' '
            << tm.tm_mday << ' ' << tm.tm_hour << '\n';
  std::cout << std::put_time(&tm, "%d/%m/%Y %H.%M") << '\n';
  std::istringstream bad("not a date");
  bad >> std::get_time(&tm, "%Y");
  std::cout << bad.fail() << '\n';
  std::istringstream half("Tue, 05:30 PM");
  half >> std::get_time(&tm, "%a, %I:%M %p");
  std::cout << tm.tm_wday << ' ' << tm.tm_hour << ' ' << tm.tm_min << '\n';
  std::function<int(int)> f = twice;
  auto p = f.target<int (*)(int)>();
  std::cout << (p && *p == twice) << (f.target<Tag>() == nullptr);
  f = Tag{5};
  f.target<Tag>()->v = 7;
  const auto &cf = f;
  std::cout << f(1) << cf.target<Tag>()->v << '\n';
  std::vector<bool> v{true, false, true};
  v.flip();
  std::cout << v[0] << v[1] << v[2];
  v[0].flip();
  std::cout << v[0];
  std::vector<bool>::swap(v[0], v[2]);
  std::cout << v[0] << v[2];
  swap(v[0], v[2]);
  std::cout << v[0] << '\n';
}
