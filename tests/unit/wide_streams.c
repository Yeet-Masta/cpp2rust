// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <locale.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <wchar.h>

static int print(wchar_t *to, size_t size, const wchar_t *format, ...) {
  va_list args;
  va_start(args, format);
  int count = vswprintf(to, size, format, args);
  va_end(args);
  return count;
}

int main() {
  setlocale(LC_ALL, "C.UTF-8");
  FILE *file = tmpfile();
  fputws(L"first \u00e9\u20ac\n", file);
  fwprintf(file, L"%d %ls\n", 42, L"w\u00efde");
  rewind(file);
  wint_t c = fgetwc(file);
  printf("%d ", (int)c);
  ungetwc(c, file);
  wchar_t line[32];
  printf("%d ", fgetws(line, 32, file) == line);
  printf("%zu %x %x\n", wcslen(line), (unsigned)line[6], (unsigned)line[7]);
  int number = 0;
  wchar_t word[16];
  printf("%d ", fwscanf(file, L"%d %ls", &number, word));
  printf("%d %ls\n", number, word);
  printf("%d %d\n", getwc(file) == L'\n', getwc(file) == WEOF);
  fclose(file);

  wchar_t text[16];
  printf("%d ", print(text, 16, L"%ls-%05d", L"\u20ac", 7));
  printf("%ls %d\n", text, print(text, 4, L"%d", 123456));
  const wchar_t *from = L"a\u20acb";
  char bytes[4];
  mbstate_t state;
  memset(&state, 0, sizeof(state));
  size_t length = wcsnrtombs(bytes, &from, 3, 4, &state);
  printf("%zu %d\n", length, (int)*from);
  printf("%d %d\n", wcscoll(L"a", L"b") < 0, wcswidth(L"a\u4e00", 2));
  wchar_t copy[8];
  printf("%td %zu\n", wcpcpy(copy, L"abc") - copy, wcsxfrm(copy, L"xyz", 8));
  return 0;
}
