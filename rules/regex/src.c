// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <regex.h>

typedef regex_t t1;
typedef regmatch_t t2;

int f1(regex_t *a0, const char *a1, int a2) { return regcomp(a0, a1, a2); }

int f2(const regex_t *a0, const char *a1, size_t a2, regmatch_t *a3, int a4) {
  return regexec(a0, a1, a2, a3, a4);
}

size_t f3(int a0, const regex_t *a1, char *a2, size_t a3) {
  return regerror(a0, a1, a2, a3);
}

void f4(regex_t *a0) { return regfree(a0); }
