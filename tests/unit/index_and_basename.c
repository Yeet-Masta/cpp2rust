// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>
#include <strings.h>
int main(void) {
  char s[] = "usr/lib/x.so";
  *index(s, '/') = ':';
  *rindex(s, '/') = ';';
  printf("%s %s\n", s, basename("usr/lib/y.so"));
  printf("%s %d\n", basename("plain"), index(s, 'q') == NULL);
  *(char *)rawmemchr(s, 'x') = 'X';
  puts(s);
}
