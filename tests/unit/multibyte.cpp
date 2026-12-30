// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cerrno>
#include <clocale>
#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <string>
int main() {
  wchar_t w[20];
  size_t n = mbstowcs(w, "abc", 20);
  printf("%zu %d %zu\n", n, w[2] == L'c', mbstowcs(nullptr, "four", 0));
  char b[20];
  n = wcstombs(b, L"xyz", 20);
  printf("%zu %s\n", n, b);
  wchar_t c;
  int len = mbtowc(&c, "q", 1);
  printf("%d %d %d %d\n", len, c == L'q', wctomb(b, L'r'), b[0] == 'r');
  printf("%d %d %d\n", mblen("ab", 2), btowc('a') == L'a', wctob(L'z'));
  printf("%zu %d\n", wcslen(L"four"), wcscmp(L"a", L"b") < 0);
  printf("%d %s\n", setlocale(LC_ALL, "no_SUCH") == nullptr,
         setlocale(LC_ALL, nullptr));
  printf("%d\n", mbstowcs(w, "\xff", 5) == (size_t)-1);
  if (setlocale(LC_ALL, "C.UTF-8")) {
    n = mbstowcs(w, "\u00e9\u20ac!", 20);
    printf("%zu %x %x\n", n, (unsigned)w[0], (unsigned)w[1]);
    n = wcstombs(b, w, 4);
    printf("%zu %zu %.*s\n", n, wcstombs(nullptr, w, 0), (int)n, b);
    printf("%d %d\n", mblen("\u20ac", 6), mbtowc(&c, "\u20ac", 2));
  }
  wchar_t *end;
  unsigned long u = wcstoul(L"ff rest", &end, 16);
  long long ll = wcstoll(L"-12", nullptr, 10);
  printf("%lu %d %lld %.1f\n", u, *end == L' ', ll, wcstof(L"1.5", nullptr));
  printf("%zu %zu %d\n", wcsspn(L"aabc", L"ab"), wcscspn(L"xyz,", L",;"),
         *wcspbrk(L"a;b", L";") == L';');
  wchar_t *copy = wcsdup(L"dup");
  printf("%ls\n", copy);
  free(copy);
  wchar_t out[16];
  len = swprintf(out, 16, L"%d-%ls-%s", 7, L"w", "n");
  printf("%d %ls\n", len, out);
  printf("%d\n", swprintf(out, 3, L"%d", 12345) < 0);
  std::wstring ws = L"wide";
  ws += L" string";
  printf("%ls %zu\n", ws.c_str(), ws.size());
  fclose(stdout);
}
