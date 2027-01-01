// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Weak functions and variables, which may have no definition.
#include <stddef.h>
#include <stdio.h>
extern int missing(int x) __attribute__((weak));
extern void *missing2(const char *) __attribute__((weak));
extern int missing_var __attribute__((weak));
extern const char missing_arr[] __attribute__((weak));
__attribute__((weak)) int present(int x) { return x + 1; }
__attribute__((weak)) int present_var = 4;
int puts(const char *) __attribute__((weak));
#pragma weak pragma_missing
extern void pragma_missing(void);
typedef int (*fn)(int);
static int call(fn f, int x) { return f ? f(x) : -1; }
int main(void) {
  if (missing != NULL)
    printf("%d\n", missing(1));
  else
    printf("no missing\n");
  if (missing)
    missing(2);
  if (!missing2)
    printf("no missing2\n");
  if (&missing_var)
    printf("%d\n", missing_var);
  else
    printf("no var\n");
  if (missing_arr)
    printf("arr\n");
  else
    printf("no arr\n");
  if (present != NULL)
    printf("%d\n", present(1));
  if (&present_var != NULL)
    printf("%d\n", present_var);
  if (puts)
    puts("puts");
  if (pragma_missing)
    pragma_missing();
  else
    printf("no pragma\n");
  fn f = missing;
  printf("%d %d %d\n", f == NULL, call(missing, 3), call(present, 3));
  f = missing ? missing : present;
  printf("%d\n", f(5));
  return missing2 == NULL && f != (void *)0 ? 0 : 1;
}
