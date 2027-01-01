// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A breakpoint is a signal that the program may handle.
#include <signal.h>
#include <stdio.h>
static void on_trap(int s) { printf("trap %d\n", s == SIGTRAP); }
int main(void) {
  signal(SIGTRAP, on_trap);
  __builtin_debugtrap();
  puts("after");
  return 0;
}
