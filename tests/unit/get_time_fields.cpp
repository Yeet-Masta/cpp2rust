// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The fields of a date that std::get_time reads.
#include <iomanip>
#include <iostream>
#include <sstream>
int main() {
  for (auto [s, f] : {std::pair{"240131", "%y%m%d"},
                      {"2024", "%y"},
                      {"123", "%y"},
                      {"1 2", "%d %m"},
                      {"99", "%d"},
                      {"31", "%d"},
                      {"32", "%d"},
                      {"60", "%H"},
                      {"366", "%j"},
                      {"367", "%j"},
                      {"5x", "%d"},
                      {"0", "%d"},
                      {"00", "%d"},
                      {"13", "%m"},
                      {"012", "%d"},
                      {"2024 54 1", "%Y %U %w"},
                      {"24 05 3", "%y %U %w"},
                      {"2024 05", "%Y %U"}}) {
    std::tm t{};
    std::istringstream i(s);
    i >> std::get_time(&t, f);
    bool fa = i.fail(), e = i.eof();
    i.clear();
    std::cout << s << ' ' << f << ' ' << fa << e << ' ' << t.tm_year << ' '
              << t.tm_mon << ' ' << t.tm_mday << ' ' << t.tm_hour << ' '
              << t.tm_yday << ' ' << t.tm_wday << ' ' << char(i.peek()) << '\n';
  }
}
