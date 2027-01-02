// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conditions that declare variables with the result of setjmp.

#include <csetjmp>
#include <cstdio>
static jmp_buf jb, kb;
static void back(int n) { longjmp(jb, n); }
int main() {
  if (int r = setjmp(jb))
    printf("if %d\n", r);
  else
    back(3);
  switch (int r = setjmp(jb)) {
  case 0:
    back(4);
    break;
  case 4:
    printf("switch %d\n", r);
    break;
  default:
    printf("no\n");
  }
  while (int r = setjmp(jb)) {
    printf("while %d\n", r);
    if (r == 1)
      break;
    back(r - 1);
  }
  static int n = 0;
  if (n++ == 0)
    back(2);
  if (volatile int k = 5; setjmp(kb) == 0) {
    printf("first\n");
    longjmp(kb, 1);
  } else
    printf("init %d\n", k);
  for (int r = setjmp(jb); r < 3; ++r) {
    printf("for %d\n", r);
    if (r == 0)
      back(2);
  }
}
