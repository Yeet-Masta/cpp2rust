// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Variables with an alignment of their own.
#include <cstdio>

alignas(64) static char buffer[3];
alignas(32) int global = 7;

static int sum(const int *p, int n) {
  int s = 0;
  while (n--)
    s += *p++;
  return s;
}

int main() {
  alignas(32) int values[5] = {1, 2, 3, 4, 5};
  alignas(128) double d = 1.5;
  alignas(64) static int calls = 2;
  values[2] += global++;
  calls++;
  buffer[1] = 'x';
  d *= 2;
  double *p = &d;
  *p += 1;
  for (int &v : values)
    v++;
  std::printf("%d %d %d %c %g\n", sum(values, 5), global, calls, buffer[1], d);
  std::printf("%zu %zu\n", alignof(decltype(global)), sizeof values);
  return 0;
}
