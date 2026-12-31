// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clocale>
#include <cstdio>
#include <cstring>
#include <ctime>
#include <cuchar>
#include <cwchar>
void show(const char *what, std::size_t n, unsigned v) {
  std::printf("%s %ld %x\n", what, (long)n, v);
}
int main() {
  std::printf("%d\n", std::setlocale(LC_ALL, "C.UTF-8") != nullptr);
  const char *s = "a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80";
  std::size_t left = std::strlen(s) + 1;
  std::mbstate_t st{};
  const char *p = s;
  while (true) {
    char32_t c = 0;
    std::size_t n = std::mbrtoc32(&c, p, left, &st);
    show("c32", n, c);
    if (n == 0)
      break;
    p += n;
    left -= n;
  }
  p = s;
  left = std::strlen(s) + 1;
  while (true) {
    char16_t c = 0;
    std::size_t n = std::mbrtoc16(&c, p, left, &st);
    show("c16", n, c);
    if (n == 0)
      break;
    if (n != (std::size_t)-3) {
      p += n;
      left -= n;
    }
  }
  p = s;
  left = std::strlen(s) + 1;
  while (true) {
    char8_t c = 0;
    std::size_t n = std::mbrtoc8(&c, p, left, &st);
    show("c8", n, c);
    if (n == 0)
      break;
    if (n != (std::size_t)-3) {
      p += n;
      left -= n;
    }
  }
  char out[8] = {};
  std::size_t n = std::c32rtomb(out, U'\u20ac', &st);
  std::printf("%zu %02x%02x%02x\n", n, (unsigned char)out[0],
              (unsigned char)out[1], (unsigned char)out[2]);
  n = std::c16rtomb(out, 0xd83d, &st);
  std::size_t n2 = std::c16rtomb(out, 0xde00, &st);
  std::printf("%zu %zu %02x%02x\n", n, n2, (unsigned char)out[0],
              (unsigned char)out[3]);
  for (char8_t c : u8"\u20ac\U0001f600z") {
    n = std::c8rtomb(out, c, &st);
    std::printf("%zu ", n);
  }
  std::printf("\n");
  wchar_t w = 0;
  n = std::mbrtowc(&w, "\xe2\x82", 2, &st);
  show("part", n, std::mbsinit(&st));
  n = std::mbrtowc(&w, "\xac", 1, &st);
  show("rest", n, w);
  n = std::mbrtowc(&w, "\xff", 1, &st);
  show("bad", n, 0);
  std::memset(&st, 0, sizeof st);
  wchar_t ws[16];
  const char *from = s;
  n = std::mbsrtowcs(ws, &from, 16, &st);
  std::printf("%zu %d %ls\n", n, from == nullptr, ws);
  const wchar_t *wf = ws;
  char back[32];
  n = std::wcsrtombs(back, &wf, 32, &st);
  std::printf("%zu %d %d\n", n, wf == nullptr, std::strcmp(back, s));
  wchar_t text[] = L"one, two,,three";
  wchar_t *save;
  for (wchar_t *t = std::wcstok(text, L", ", &save); t;
       t = std::wcstok(nullptr, L", ", &save))
    std::printf("[%ls]", t);
  std::printf("\n");
  int a = 0;
  float f = 0;
  wchar_t word[16];
  std::printf("%d", std::swscanf(L"12 3.5 word", L"%d %f %ls", &a, &f, word));
  std::printf(" %d %.1f %ls\n", a, f, word);
  std::tm tm{};
  tm.tm_year = 120;
  tm.tm_mon = 1;
  tm.tm_mday = 3;
  wchar_t date[32];
  n = std::wcsftime(date, 32, L"%Y-%m-%d", &tm);
  std::printf("%zu %ls\n", n, date);
  std::printf("%d %zu %d\n", wcscasecmp(L"HeLLo", L"hEllO"),
              wcsnlen(L"abcdef", 3), wcwidth(L'\u4e00'));
  wchar_t cat[16] = L"ab";
  std::wcsncat(cat, L"cdef", 2);
  std::printf("%ls %.2Lf\n", cat, std::wcstold(L"2.25x", nullptr));
}
