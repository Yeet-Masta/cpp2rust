// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
extern char **environ;
int main(void) {
  int n = 0;
  for (char **e = environ; *e; ++e)
    ++n;
  printf("%d\n", n > 0);
  return 0;
}
