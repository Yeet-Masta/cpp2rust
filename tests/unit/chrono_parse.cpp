// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cassert>
#include <chrono>
#include <iostream>
#include <sstream>
#include <string>

using namespace std::chrono;

template <class T> static void read(const char *format, const char *text) {
  std::istringstream in(text);
  T value{};
  in >> parse(format, value);
  std::cout << format << " of '" << text << "': ";
  if (in.fail()) {
    std::cout << "fail\n";
  } else {
    std::cout << value << '\n';
  }
}

int main() {
  read<sys_seconds>("%F %T", "2024-02-29 13:14:15");
  read<sys_seconds>("%F %T %z", "2024-02-29 13:14:15 +0530");
  read<sys_seconds>("%F", "2024-01-01");
  read<sys_time<milliseconds>>("%Y/%m/%d %H:%M:%S", "2024/02/29 13:14:15.678");
  read<local_seconds>("%F %R", "2024-02-29 13:14");
  read<sys_days>("%d %b %Y", "7 Mar 1999");
  read<sys_days>("%A, %B %d, %Y", "Monday, march 08, 1999");
  read<sys_days>("%F", "2023-02-29");
  read<year_month_day>("%D", "12/31/99");
  read<year_month_day>("%Y-%j", "2024-060");
  read<year_month_day>("%G-W%V-%u", "2020-W53-7");
  read<year_month_day>("%F", "2024-13-01");
  read<year_month_day>("%F", "2024-1-1");
  read<year_month>("%Y %b", "2024 feb");
  read<month_day>("%m-%d", "02-29");
  read<month>("%B", "september");
  read<weekday>("%a", "wed");
  read<year>("%y", "70");
  read<day>("%d", "31");
  read<seconds>("%H:%M:%S", "01:02:03");
  read<minutes>("%H:%M", "100:02");
  read<milliseconds>("%S", "5.25");
  read<seconds>("%I:%M:%S %p", "12:00:01 AM");
  read<seconds>("%I:%M %p", "11:59 pm");

  {
    std::istringstream in("2024-01-02T03:04:05 +02:30 EET rest");
    sys_seconds time;
    std::string zone;
    std::string rest;
    minutes offset{};
    in >> parse("%FT%T %Ez %Z", time, zone, offset) >> rest;
    std::cout << time << ' ' << zone << ' ' << offset << ' ' << rest << '\n';
  }
  {
    std::istringstream in("10:20,11:30;");
    minutes a{};
    minutes b{};
    char comma = 0;
    in >> parse("%H:%M", a) >> comma >> parse(std::string("%H:%M"), b);
    std::cout << a << comma << b << ' ' << in.good() << '\n';
    from_stream(in, "!%M", a);
    assert(in.fail() && a == 620min);
  }
  return 0;
}
