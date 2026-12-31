// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <signal.h>
#include <stdio.h>
int main(void) {
  void (*a)(int) = SIG_IGN, (*b)(int) = SIG_DFL, (*c)(int) = SIG_ERR;
  printf("%d %d %d %d\n", a == SIG_IGN, b == SIG_DFL, c == SIG_ERR, a == c);
  return 0;
}
