// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <chrono>
#include <format>
#include <iostream>
#include <string>

using namespace std::chrono;

// Writes a value with each of the conversions.
template <class T> void convert(const T &value, const char *letters) {
  std::string text;
  for (; *letters != '\0'; ++letters) {
    const std::string spec = std::string("{:%") + *letters + "}";
    text += *letters;
    text += '=' + std::vformat(spec, std::make_format_args(value)) + ' ';
  }
  std::cout << text << '\n';
}

void write_all() {
  sys_days d{2024y / 3 / 5};
  auto t = d + 13h + 4min + 9s + 87ms;
  std::cout << std::format(
                   "[{:>12%F}] [{:*^14%H:%M}] [{:%Y/%m %% x}] [{:%Ez %OS}]", d,
                   t, d, t)
            << '\n';
  std::cout << std::format("{} {} {} {} {}", 5ms, 1.23456789s, d,
                           floor<seconds>(t), -5min)
            << '\n';
  std::cout << 5ms << ' ' << 3h << ' ' << 2024y / March / 5 << ' ' << Monday
            << ' ' << 1.5s << ' ' << duration<int, std::ratio<7>>(3)
            << duration<int, std::ratio<2, 7>>(3) << '\n';
  std::cout << t << ' ' << d << ' ' << Monday[2] << ' ' << Friday[last] << ' '
            << March / 3 << ' ' << March / last << ' ' << May / Monday[7] << ' '
            << May / Monday[last] << '\n';
  std::cout << 2024y / May << ' ' << 2024y / 2 / last << ' '
            << 2024y / 2 / Tuesday[3] << ' ' << 2024y / 2 / Tuesday[last] << ' '
            << 2023y / 2 / 29 << ' ' << month{13} << ' ' << day{40} << ' '
            << weekday{9} << ' ' << hh_mm_ss{3661001ms} << '\n';
  std::cout << sys_days{2024y / 2 / Tuesday[3]}
            << sys_days{2024y / February / Thursday[last]}
            << sys_days{February / last / 2023} << ' '
            << local_days{2024y / 1 / 1} + 5h << '\n';
  std::cout << year_month_weekday{d}.index() << (2024y / 5 - 2023y / 7).count()
            << ' ' << 2024y / 1 / 31 + months{13} << ' '
            << 2024y / 11 + months{3} << ' '
            << hh_mm_ss<microseconds>::fractional_width << '\n';
  try {
    std::cout << std::vformat("{:%Y}", std::make_format_args(Monday));
  } catch (const std::format_error &e) {
    std::cout << e.what() << '\n';
  }
  const std::string zone = "CET";
  const seconds offset(3600);
  std::cout << std::format("{:%Z %z %H}",
                           local_time_format(local_days{2024y / 1 / 1} + 5h,
                                             &zone, &offset))
            << '\n';
}

int main() {
  const auto time = sys_days{2024y / 3 / 5} + 13h + 4min + 9s + 87ms;
  convert(time, "aAbBcCdDeFgGhHIjmMpRrSTuUVwWxXyYzZ%");
  convert(sys_days{1970y / 1 / 1} - 1ms, "aAbBcCdDeFgGhHIjmMpRrSTuUVwWxXyYzZ");
  for (int y = 1998; y < 2030; ++y) {
    convert(sys_days{year{y} / 1 / 1} + 0ms, "UVWGgju");
    convert(sys_days{year{y} / 12 / 31} + 0ms, "UVWGgju");
  }
  convert(-3661s, "HMSTRQqj");
  convert(1.5s, "SQqT");
  convert(duration<double, std::milli>(1500.25), "SQqT");
  convert(duration<int, std::ratio<1, 3>>(4), "SQqT");
  std::cout << std::format("[{:>12%F}] [{:*^14%H:%M}] [{:%Ez %OS}]\n", time,
                           time, time);
  try {
    std::cout << std::vformat("{:%Y}", std::make_format_args(Monday));
  } catch (const std::format_error &error) {
    std::cout << error.what() << '\n';
  }
  write_all();
}
