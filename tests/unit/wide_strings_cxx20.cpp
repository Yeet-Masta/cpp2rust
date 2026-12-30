// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cctype>
#include <cstdio>
#include <cwchar>
#include <string>
#include <string_view>
using namespace std::literals;
struct ci : std::char_traits<char> {
  static bool eq(char a, char b) { return tolower(a) == tolower(b); }
  static bool lt(char a, char b) { return tolower(a) < tolower(b); }
  static int compare(const char *a, const char *b, size_t n) {
    for (; n--; ++a, ++b) {
      if (lt(*a, *b))
        return -1;
      if (lt(*b, *a))
        return 1;
    }
    return 0;
  }
  static const char *find(const char *s, size_t n, const char &c) {
    for (; n--; ++s)
      if (eq(*s, c))
        return s;
    return nullptr;
  }
};
typedef std::basic_string<char, ci> cistr;
constexpr size_t cx() {
  std::u32string s = U"abc";
  s += U"def";
  return s.find(U'e') + s.size();
}
int main() {
  static_assert(cx() == 10);
  cistr a = "Hello", b = "hELLO";
  printf("%d %d %zu %s\n", a == b, a < b, a.find("LL"), (a + b).c_str());
  std::u8string u = u8"h\u00e9";
  printf("%zu %s\n", u.size(), (const char *)u.c_str());
  std::wstring_view v = L"view";
  std::wstring w(v);
  w += v;
  w = v.substr(1);
  printf("%zu %d %d %d\n", w.size(), w == L"iew"sv, w.starts_with(L"ie"),
         w.ends_with(L'x'));
  std::wstring x = L"q"s + L"r";
  std::wstring_view back = x;
  printf("%zu %zu\n", back.size(), wcslen(x.c_str()));
  printf("%d %d\n", std::stoi(L"42"), (int)std::to_wstring(-17).size());
  printf("%g\n", std::stod(L"2.5x"));
  printf("%d\n", (int)std::to_wstring(3.5)[2]);
  auto r = u"ab"s <=> u"ac"s;
  printf("%d %d\n", r < 0,
         std::hash<std::u16string>()(u"ab") ==
             std::hash<std::u16string_view>()(u"ab"));
  std::erase(x, L'q');
  printf("%zu\n", x.size());
}
