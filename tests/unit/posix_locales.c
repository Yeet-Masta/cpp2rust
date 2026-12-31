// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <langinfo.h>
#include <locale.h>
#include <monetary.h>
#include <net/if.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <wchar.h>
#include <wordexp.h>
int main(void) {
  printf("%s\n", setlocale(LC_ALL, "C"));
  struct lconv *conv = localeconv();
  printf("[%s] [%s] [%s] %d\n", conv->decimal_point, conv->thousands_sep,
         conv->currency_symbol, conv->frac_digits == 127);
  locale_t c = newlocale(LC_ALL_MASK, "C", (locale_t)0);
  printf("%d\n", c != (locale_t)0);
  char *end;
  printf("%g %s\n", strtod_l("2.5x", &end, c), end);
  printf("%ld %lu\n", strtol_l("-42", 0, 10, c), strtoul_l("ff", 0, 16, c));
  time_t t = 86400;
  struct tm tm;
  gmtime_r(&t, &tm);
  char text[64];
  strftime_l(text, sizeof text, "%A %d %B %Y", &tm, c);
  puts(text);
  locale_t old = uselocale(c);
  printf("%d %d\n", old == LC_GLOBAL_LOCALE, uselocale((locale_t)0) == c);
  uselocale(old);
  locale_t copy = duplocale(c);
  freelocale(c);
  freelocale(copy);
  printf("%zd ", strfmon(text, sizeof text, "%n", 1234.567));
  puts(text);
  printf("%zd ", strfmon(text, sizeof text, "[%8.2i]", 2.5));
  puts(text);
  setenv("NAME", "two words", 1);
  wordexp_t words;
  printf("%d\n", wordexp("one $NAME 'a b' \"$NAME\"", &words, 0));
  for (size_t i = 0; i < words.we_wordc; ++i)
    printf("<%s>", words.we_wordv[i]);
  puts("");
  wordfree(&words);
  printf("%d\n", wordexp("a | b", &words, 0) == WRDE_BADCHAR);
  struct if_nameindex *list = if_nameindex();
  int loop = 0;
  for (struct if_nameindex *i = list; i->if_index || i->if_name; ++i)
    loop |= !strcmp(i->if_name, "lo");
  if_freenameindex(list);
  printf("%d\n", loop);
  char name[IF_NAMESIZE];
  printf("%s %u\n", if_indextoname(if_nametoindex("lo"), name),
         if_nametoindex("nosuch"));
  return 0;
}
