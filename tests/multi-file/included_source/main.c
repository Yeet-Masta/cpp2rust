// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A file that is compiled and also included by another one.
#define ONLY_HELPERS
#include <stdio.h>

#include "squares.c"

int main(void) {
  printf("%d %d\n", sum_of_squares(4), add_int(square(3), 1));
  printf("%d %d\n", first_value(), second_value());
  return 0;
}
