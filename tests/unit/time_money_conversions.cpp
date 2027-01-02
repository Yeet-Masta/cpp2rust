// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Input of dates and money, and conversions of wide strings.
#include <codecvt>
#include <ctime>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <locale>
#include <sstream>
#include <string>
int main() {
  std::wstring_convert<std::codecvt_utf8<wchar_t>> c;
  std::string bytes = c.to_bytes(L"\u00e9\u20ac");
  std::cout << bytes.size() << c.from_bytes(bytes).size() << c.converted()
            << '\n';
  std::istringstream s("1,234 12345 0x1F 2.5e3 24/03/05 rest");
  long a;
  double d;
  std::tm tm{};
  s >> a;
  std::cout << a << s.get() << '\n';
  s >> a;
  std::cout << a << '\n';
  s >> a >> std::hex >> a >> d >> std::get_time(&tm, "%y/%m/%d");
  std::cout << a << ' ' << d << ' ' << tm.tm_year << tm.tm_mon << tm.tm_mday
            << ' ' << tm.tm_wday << ' ' << tm.tm_yday << '\n';
  std::istringstream money("-1234");
  long double units = 0;
  money >> std::get_money(units);
  std::cout << double(units) << '\n';
  std::cout << std::put_money("12345") << ' '
            << std::put_time(&tm, "%Y-%m-%d %a") << '\n';
  const char *text = "2024-02-29";
  std::ios_base::iostate err = std::ios_base::goodbit;
  std::istringstream t(text);
  const auto &facet = std::use_facet<std::time_get<char>>(t.getloc());
  std::tm day{};
  const char format[] = "%Y-%m-%d";
  facet.get(std::istreambuf_iterator<char>(t), std::istreambuf_iterator<char>(),
            t, err, &day, format, format + 8);
  std::cout << day.tm_year << day.tm_mon << day.tm_mday << day.tm_wday << ' '
            << day.tm_yday << (err == std::ios_base::eofbit) << '\n';
}
