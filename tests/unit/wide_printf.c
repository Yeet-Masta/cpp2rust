// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <wchar.h>
int main(void) {
  wprintf(L"%d %ls %s\n", 5, L"wide", "narrow");
  fputws(L"line\n", stdout);
  putwchar(L'x');
  fputwc(L'\n', stdout);
  fwprintf(stdout, L"%5.1f|\n", 2.25);
  return 0;
}
