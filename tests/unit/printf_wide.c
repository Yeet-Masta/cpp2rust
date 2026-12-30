// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <wchar.h>
int main(void) {
  printf("[%ls] [%8ls] [%-8ls] [%.3ls] [%lc] [%5lc]\n", L"hello", L"hi", L"hi",
         L"hello", L'x', L'y');
  char b[20];
  snprintf(b, sizeof b, "%ls", L"wide");
  puts(b);
  return 0;
}
