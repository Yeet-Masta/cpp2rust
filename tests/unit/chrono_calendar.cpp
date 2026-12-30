// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <fstream>
int main() {
  using namespace std::chrono;
  year_month_day d = 2024y / 2 / 29;
  sys_days s = d;
  printf("%ld %d\n", (long)s.time_since_epoch().count(), d.ok());
  year_month_day e = s + days(366);
  printf("%d-%u-%u %u\n", (int)e.year(), (unsigned)e.month(), (unsigned)e.day(),
         weekday(s).c_encoding());
  auto l = 2023y / February / last;
  printf("%u %d %d\n", (unsigned)l.day(), l < d, weekday(s) == Thursday);
  hh_mm_ss h(3723s + 5ms);
  printf("%ld %ld %ld %ld\n", (long)h.hours().count(),
         (long)h.minutes().count(), (long)h.seconds().count(),
         (long)h.subseconds().count());
  auto t = floor<days>(sys_seconds(100000s));
  printf("%ld %ld\n", (long)t.time_since_epoch().count(),
         (long)round<seconds>(1500ms).count());
  auto m = d + months(12);
  printf("%d %d\n", (int)m.year(), m.ok());
  system_clock::time_point p = system_clock::from_time_t(1000);
  printf("%ld %d\n", (long)system_clock::to_time_t(p + 1h), p < p + 1ns);
  minutes mi = 90min;
  mi %= hours(1);
  printf("%ld\n", (long)mi.count());
  printf("%d\n", duration<double, std::milli>(1.5s).count() == 1500);
}
