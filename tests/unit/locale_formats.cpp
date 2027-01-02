// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::format with a locale, and details of the classes for threads.
#include <barrier>
#include <chrono>
#include <format>
#include <future>
#include <iostream>
#include <iterator>
#include <locale>
#include <sstream>
#include <stop_token>
#include <thread>
struct punct : std::numpunct<char> {
  char do_thousands_sep() const override { return '\''; }
  char do_decimal_point() const override { return ';'; }
  std::string do_grouping() const override { return "\2\3"; }
  std::string do_truename() const override { return "yes"; }
};
int main() {
  std::locale loc(std::locale(), new punct);
  std::cout << std::format(
      loc, "{:Ld} {:L} {:.1Lf} {:L} {:#Lx} {:010L} {:.2Lf} {:Le} {}\n", 1234567,
      true, 12.5, 1e30, 0xabcdef, 1234, 12345.678, 1234.5, 1234567);
  std::cout << std::formatted_size(loc, "{:L}", 12345) << '\n';
  std::packaged_task<int(int)> task([](int i) {
    std::cout << "called\n";
    return i;
  });
  task(3);
  try {
    task(4);
  } catch (const std::future_error &e) {
    std::cout << e.what() << '\n';
  }
  std::cout << task.get_future().get() << '\n';
  std::stop_source source;
  std::stop_token token = source.get_token();
  std::stop_callback callback(std::move(token), [] { std::cout << "stop\n"; });
  std::cout << token.stop_possible() << '\n';
  source.request_stop();
  using namespace std::chrono;
  std::cout
      << unsigned(month{3} + months{std::numeric_limits<months::rep>::max()})
      << unsigned(month{3} - months{std::numeric_limits<months::rep>::min()})
      << (weekday{3} - days{std::numeric_limits<days::rep>::min()}).c_encoding()
      << '\n';
  std::wostringstream w;
  w << sys_days{2024y / 2 / 29} << L' ' << sys_time<seconds>{100s};
  std::wstring ws = w.str();
  std::cout << std::string(ws.begin(), ws.end()) << '\n';
  try {
    (void)std::vformat("{:.4}", std::make_format_args(*new sys_days{}));
  } catch (const std::format_error &) {
    std::cout << "error\n";
  }
  const std::ostreambuf_iterator<char> none;
  std::cout << std::format_to(none, "").failed() << '\n';
  std::barrier<> b(2);
  auto arrived = b.arrive();
  std::thread t([&] { (void)b.arrive(); });
  b.wait(std::move(arrived));
  t.join();
}
