// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Locales with facets of the program, and the manipulators that use them.

#include <cstdio>
#include <ctime>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <locale>
#include <sstream>
#include <streambuf>
#include <string>
#include <vector>
struct Upper : std::streambuf {
  std::streambuf *to;
  int n = 0;
  explicit Upper(std::streambuf *t) : to(t) {}
  int_type overflow(int_type c) override {
    if (traits_type::eq_int_type(c, traits_type::eof()))
      return traits_type::not_eof(c);
    ++n;
    return to->sputc(char(std::toupper(c)));
  }
  int sync() override { return to->pubsync(); }
};
struct Commas : std::numpunct<char> {
  char do_thousands_sep() const override { return '\''; }
  std::string do_grouping() const override { return "\3"; }
  std::string do_truename() const override { return "yes"; }
  char do_decimal_point() const override { return ','; }
};
struct Euro : std::moneypunct<char, false> {
  std::string do_curr_symbol() const override { return "EUR"; }
  int do_frac_digits() const override { return 2; }
  std::string do_grouping() const override { return "\3"; }
  std::string do_negative_sign() const override { return "()"; }
  pattern do_pos_format() const override {
    return {{symbol, space, sign, value}};
  }
  pattern do_neg_format() const override {
    return {{sign, symbol, space, value}};
  }
};
int main() {
  std::streambuf *old = std::cout.rdbuf();
  Upper up(old);
  std::cout.rdbuf(&up);
  std::cout << "hello " << 42 << ' ' << 1.5 << std::endl;
  std::cout.rdbuf(old);
  std::cout << up.n << "\n";
  std::ostringstream o;
  o.imbue(std::locale(std::locale::classic(), new Commas));
  o << 1234567 << ' ' << 1234567.25 << ' ' << std::fixed << std::setprecision(2)
    << 9876543.21 << ' ' << std::boolalpha << true << ' ' << -1000;
  std::cout << o.str() << "\n";
  std::istringstream i("1'234'567 3,5 yes 12'34");
  i.imbue(o.getloc());
  int a;
  double d;
  bool b;
  int bad = 0;
  i >> a >> d >> std::boolalpha >> b;
  std::cout << a << ' ' << d << ' ' << b << ' ' << i.good() << "\n";
  i >> bad;
  std::cout << i.fail() << ' ' << bad << "\n";
  std::ostringstream m;
  m.imbue(std::locale(std::locale::classic(), new Euro));
  m << std::showbase << std::put_money(1234567.0L) << '|'
    << std::put_money("-1234567") << '|' << std::noshowbase
    << std::put_money("5") << '|' << std::setw(20) << std::internal
    << std::setfill('*') << std::put_money("-789") << '|' << std::left
    << std::setw(12) << std::put_money("1") << '|';
  std::cout << m.str() << "\n";
  std::istringstream mi("(EUR 1,234.56)");
  mi.imbue(m.getloc());
  long double units = 0;
  mi >> std::get_money(units);
  std::cout << units << ' ' << mi.fail() << mi.eof() << "\n";
  std::tm t{};
  t.tm_year = 124;
  t.tm_mon = 1;
  t.tm_mday = 29;
  t.tm_hour = 13;
  t.tm_min = 5;
  t.tm_sec = 9;
  t.tm_wday = 4;
  std::cout << std::put_time(&t, "%Y-%m-%d %H:%M:%S %a %B %p %%") << "\n";
  std::istringstream ti("Thursday, 2023-dec-24 07:08 pm x");
  std::tm r{};
  ti >> std::get_time(&r, "%A, %Y-%b-%d %I:%M %p");
  std::cout << r.tm_year << ' ' << r.tm_mon << ' ' << r.tm_mday << ' '
            << r.tm_hour << ' ' << r.tm_min << ' ' << r.tm_wday << ' '
            << ti.fail() << "\n";
  std::cout << std::quoted("a\"b\\c") << ' ' << std::hex << std::showbase << 255
            << ' ' << std::oct << 8 << std::dec << ' ' << std::setw(8)
            << std::left << 12 << '|' << std::right << std::setw(8) << -12
            << '|' << std::internal << std::setw(8) << -12 << "|\n";
  std::cout << 1e10 << ' ' << 1e-5 << ' ' << 0.1f << ' ' << 123456789.0 << ' '
            << std::scientific << 12.5 << ' ' << std::hexfloat << 1.0
            << std::defaultfloat << ' ' << std::showpoint << 2.0 << "\n";
  std::stringstream s("one two 3 0x1f 077 1.5e3 z");
  std::string w1, w2;
  int n3, n4, n5;
  double f;
  char z;
  s >> w1 >> w2 >> n3 >> std::hex >> n4 >> std::oct >> n5 >> std::dec >> f >> z;
  std::cout << std::noshowpoint << w1 << w2 << n3 << ' ' << n4 << ' ' << n5
            << ' ' << f << z << s.eof() << "\n";
  s.clear();
  s.seekg(4);
  std::string line;
  std::getline(s, line, '3');
  std::cout << '[' << line << "] " << s.tellg() << ' ' << s.tellp() << "\n";
  std::cout << std::use_facet<std::ctype<char>>(std::locale()).toupper('q')
            << std::isdigit('5', std::locale()) << std::locale().name() << "\n";
  {
    std::ofstream f("test_locale_facets.txt");
    f << "line 1\nline 2\n" << 3.25;
  }
  {
    std::fstream f("test_locale_facets.txt", std::ios::in | std::ios::out);
    std::string l;
    std::getline(f, l);
    f.seekp(0);
    f << "LINE";
    f.seekg(0);
    std::getline(f, l);
    std::cout << l << ' ' << f.tellg() << "\n";
  }
  std::remove("test_locale_facets.txt");
  {
    std::ifstream f("/nonexistent");
    std::cout << f.is_open() << !f << "\n";
    f.exceptions(std::ios::goodbit);
    try {
      f.exceptions(std::ios::failbit);
    } catch (const std::ios_base::failure &e) {
      std::cout << "failure " << (e.code() == std::io_errc::stream) << "\n";
    }
  }
}
