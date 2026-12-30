// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <wchar.h>
#include <wctype.h>

int main(void) {
  time_t t = 1000000000;
  struct tm *g = gmtime(&t);
  printf("%d-%d-%d %d:%d:%d %d %d\n", g->tm_year + 1900, g->tm_mon + 1,
         g->tm_mday, g->tm_hour, g->tm_min, g->tm_sec, g->tm_wday, g->tm_yday);
  printf("%s", asctime(g));
  struct tm a = {.tm_year = 100, .tm_mon = 13, .tm_mday = 40};
  time_t m = timegm(&a);
  printf("%ld %d %d %d\n", (long)m, a.tm_year, a.tm_mon, a.tm_mday);
  struct tm b = {0};
  char *end = strptime("2024-02-29 rest", "%Y-%m-%d", &b);
  printf("%d %d %d [%s]\n", b.tm_year, b.tm_mon, b.tm_mday, end);
  b.tm_isdst = -1;
  time_t loc = mktime(&b);
  struct tm *back = localtime(&loc);
  printf("%d %g %d\n", back->tm_mday, difftime(loc + 5, loc), clock() >= 0);
  printf("%s", ctime(&t));

  wchar_t w[32];
  wcscpy(w, L"hello");
  wcscat(w, L" world");
  printf("%d %d %d\n", (int)wcslen(w), wcscmp(w, L"hello") > 0,
         wcsncmp(w, L"help", 3));
  printf("%d %d %d\n", (int)(wcschr(w, L'o') - w), (int)(wcsrchr(w, L'o') - w),
         (int)(wcsstr(w, L"wor") - w));
  wcsncpy(w, L"ab", 4);
  printf("%d %d\n", w[3], w[4]);
  wmemset(w, L'x', 3);
  wmemcpy(w + 1, L"yz", 2);
  printf("%lc%lc%lc %d %d\n", w[0], w[1], w[2], wmemcmp(w, L"xy", 2),
         wmemchr(w, L'z', 4) == w + 2);
  wchar_t *e;
  long n = wcstol(L"  -42 tail", &e, 10);
  printf("%ld %d %g\n", n, (int)wcslen(e), wcstod(L"1.5", NULL));
  printf("%d %d %d\n", !!iswalpha(L'a'), !!iswspace(L'a'), towupper(L'b'));
  return 0;
}
