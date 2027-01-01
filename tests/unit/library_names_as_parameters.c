// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <libgen.h>
#include <stdio.h>
static void show(const char *dirname, const char *basename) {
  printf("%s %s\n", dirname, basename);
}
int main(void) {
  char a[] = "/usr/lib/x", b[] = "/usr/lib/x";
  show(dirname(a), basename(b));
  return 0;
}
