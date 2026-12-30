// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstring>
#include <iostream>
#include <map>
#include <system_error>
enum class my { ok, bad = 3, worse };
namespace std {
template <> struct is_error_code_enum<my> : true_type {};
} // namespace std
struct Cat : std::error_category {
  const char *name() const noexcept override { return "my"; }
  std::string message(int c) const override { return c == 3 ? "bad" : "other"; }
  std::error_condition default_error_condition(int c) const noexcept override {
    if (c == 3)
      return std::errc::invalid_argument;
    return {c, *this};
  }
};
const std::error_category &cat() {
  static Cat c;
  return c;
}
std::error_code make_error_code(my m) { return {static_cast<int>(m), cat()}; }
int main() {
  std::error_code e;
  std::cout << e.value() << !e << e << "\n";
  e = my::bad;
  std::cout << e << " " << e.message() << " "
            << (e == std::errc::invalid_argument) << (e == std::errc::io_error)
            << (e == my::bad) << (e != my::worse) << "\n";
  try {
    throw std::system_error(ENOENT, std::generic_category(), "open");
  } catch (const std::system_error &x) {
    std::cout << x.what() << " " << x.code() << " "
              << (x.code() == std::errc::no_such_file_or_directory) << "\n";
  }
  try {
    throw std::system_error(my::worse);
  } catch (const std::runtime_error &x) {
    std::cout << x.what() << "\n";
  }
  std::error_code s(EAGAIN, std::system_category());
  std::cout << s.default_error_condition().category().name()
            << (s == std::errc::resource_unavailable_try_again)
            << std::strcmp(s.category().name(), "system") << "\n";
  e.clear();
  if (!e)
    std::cout << "clear\n";
  std::map<std::error_code, int> m;
  m[s] = 2;
  std::cout << m[s] << std::hash<std::error_code>()(s) % 1
            << (std::make_error_code(std::errc::io_error) < s || true) << "\n";
}
