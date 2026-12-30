// ADDITIONAL_COMPILE_FLAGS: -std=c++20

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <climits>
#include <cstdio>
#include <format>
#include <iterator>
#include <limits>
#include <string>
#include <string_view>
#include <vector>
template <class... A> void p(std::format_string<A...> f, A &&...a) {
  std::string s = std::format(f, std::forward<A>(a)...);
  printf("%s\n", s.c_str());
}
template <class... A> void bad(std::string_view f, A... a) {
  try {
    std::string s = std::vformat(f, std::make_format_args(a...));
    printf("no error %s\n", s.c_str());
  } catch (const std::format_error &e) {
    printf("[%s]\n", e.what());
  }
}
struct Point {
  int x, y;
};
template <> struct std::formatter<Point> {
  char kind = 'p';
  constexpr auto parse(std::format_parse_context &c) {
    auto it = c.begin();
    if (it != c.end() && *it != '}') {
      kind = *it++;
    }
    return it;
  }
  auto format(const Point &p, std::format_context &c) const {
    return kind == 'p' ? std::format_to(c.out(), "({}, {})", p.x, p.y)
                       : std::format_to(c.out(), "x={} y={}", p.x, p.y);
  }
};
enum class Color { Red, Green };
template <> struct std::formatter<Color> : std::formatter<std::string_view> {
  auto format(Color c, std::format_context &ctx) const {
    return std::formatter<std::string_view>::format(
        c == Color::Red ? "red" : "green", ctx);
  }
};
struct Hex {
  int v;
};
template <> struct std::formatter<Hex> : std::formatter<int> {
  auto format(const Hex &h, auto &ctx) const {
    auto out = ctx.out();
    *out++ = '<';
    ctx.advance_to(out);
    out = std::formatter<int>::format(h.v, ctx);
    *out++ = '>';
    return out;
  }
};
int main() {
  p("hello");
  p("{{}} {} {{{}}}", 1, 2);
  p("{1} {0} {1}", "a", 'b');
  p("{}|{}|{}|{}", true, 'x', "lit", std::string("str"));
  p("{:5}|{:<5}|{:>5}|{:^5}|{:*^6}|{:05}|{:+}|{: }|{:-}", 42, 42, 42, 42, 42,
    42, 42, 42, -42);
  p("{:b} {:#b} {:#B} {:o} {:#o} {:x} {:#x} {:X} {:#X} {:#010x} {:c}", 10, 10,
    10, 10, 10, 255, 255, 255, 255, 255, 65);
  p("{:d} {:x} {:5} {:>5} {:c}", 'a', 'a', 'a', 'a', 'a');
  p("{:d} {:s} {:7} {:>7} {:#x}", true, false, true, true, true);
  p("{} {} {} {}", LLONG_MIN, ULLONG_MAX, INT_MIN, (short)-3);
  p("{} {}", (unsigned char)200, (signed char)-5);
  p("{} {} {} {} {}", 1.5, 0.1f, 1e100, 1.0, 100000000.0);
  p("{:.2f} {:8.3f} {:<8.3f}| {:08.2f} {:+.1e} {:g} {:G} {:a} {:A}", 3.14159,
    2.5, 2.5, -3.14159, 12345.678, 0.0001, 1e-10, 1.0, 255.5);
  p("{:#.0f} {:#g} {:#x} {:#.3g} {:.3} {:#}", 3.0, 1.5, 0, 100.0, 3.14159, 2.0);
  p("{} {} {:05} {:+} {:F}", 1.0 / 0.0, -1.0 / 0.0, 1.0 / 0.0,
    0.0 / 0.0 * -1 == 0 ? 1.0 : 2.0, 1.0 / 0.0);
  p("{:>{}} {:.{}f} {:{}.{}f}|", 7, 5, 3.14159, 2, 2.71828, 9, 3);
  p("{0:>{1}} {2:.{3}f}", 7, 5, 3.14159, 2);
  p("{:10}|{:<10}|{:>10}|{:^10}|{:.2}|{:-^10.3}|{:s}", "abc", "abc", "abc",
    "abc", "abcdef", "abcdef", "s");
  p("{} {}", nullptr, (void *)nullptr);
  p("{} {:q} {:>8} {:^7}|", Point{1, 2}, Point{3, 4}, Color::Green, Color::Red);
  p("{:05} {:#x}", Hex{42}, Hex{255});
  p("{:*^10}|{:é>5}|{:5}|{:.3}", "é", 7, "日本", "日本語");
  p("{} {:x}", (__int128)1 << 100, (unsigned __int128)1 << 127);
  p("{:L} {:L} {:.3Lf}", 1234567, true, 1.5);
  p("{}", std::string_view("view"));
  std::string s;
  std::format_to(std::back_inserter(s), "{}-{}", 1, 2);
  char buf[10];
  auto r = std::format_to_n(buf, 4, "{}", 1234567);
  *r.out = 0;
  printf("%s %s %ld %zu\n", s.c_str(), buf, (long)r.size,
         std::formatted_size("{:10}", 1));
  std::vector<char> v;
  std::format_to(std::back_inserter(v), "{}", 3.5);
  printf("%zu\n", v.size());
  char *e = std::format_to(buf, "{:03}", 7);
  *e = 0;
  printf("%s\n", buf);
  bad("{");
  bad("}");
  bad("{}");
  bad("{0} {}", 1, 2);
  bad("{} {1}", 1, 2);
  bad("{:z}", 1);
  bad("{:.}", 1.0);
  bad("{:s}", 1);
  bad("{:d}", "a");
  bad("{:{}}", 1, -1);
  bad("{:{}}", 1, "a");
  bad("{:c}", 1000);
  bad("{:+}", true);
  bad("{:#}", 'a');
  bad("{:.99999f}", 1.0);
  bad("{x}", 1);
  bad("{:", 1);
  bad("{:5", 1);
  bad("{0", 1);
  bad("{:00}", 1);
  bad("{:{", 1);
  auto w = std::format(L"{} {:>5} {}", 1, L"ab", 2.5);
  printf("%ls\n", w.c_str());
  double big = 1e300;
  printf("%zu\n", std::format("{:f}", big).size());
  p("{:.50f}", 0.1);
  p("{:.0f} {:.0e} {:.0g}", 2.5, 2.5, 2.5);
  p("{:e} {:E}", 0.0, 1.5);
  p("{:#.4g} {:#g} {:#g} {:#e} {:#a}", 0.0001, 0.0, 1e10, 1.0, 1.0);
  auto args = std::make_format_args(s);
  (void)args;
  std::visit_format_arg(
      [](auto a) {
        if constexpr (std::is_same_v<decltype(a), int>)
          printf("int %d\n", a);
        else
          printf("other\n");
      },
      std::basic_format_arg<std::format_context>());
}
