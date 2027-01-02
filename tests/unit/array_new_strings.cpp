// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays that new initializes with strings and lists in parentheses.
#include <cstdio>
#include <cstring>
struct Aggr {
  int a, b, c;
};
char *c0 = new char[]{"global"};
const wchar_t *w0 = new const wchar_t[]{L"wide"};
Aggr *g1 = new Aggr[]({1, 2, 3}, {4});
int *g2 = new int[](1, 2, 3);
int main() {
  puts(c0);
  printf("%ls %d %d\n", w0, g1[1].a, g1[1].c);
  printf("%d\n", g2[2]);
  char *d1 = new char[]("foo");
  char *d2 = new char[8]("foo");
  char *d3 = new char[6]{"ab"};
  int n = 5;
  char *d4 = new char[n]{"xyz"};
  puts(d1);
  puts(d2);
  puts(d3);
  puts(d4);
  d2[3] = 'x';
  puts(d2);
  char (*m)[4] = new char[2][4]{"abc", "de"};
  puts(m[0]);
  puts(m[1]);
  printf("%d\n", d4[4]);
  delete[] c0;
  delete[] w0;
  delete[] g1;
  delete[] g2;
  delete[] d1;
  delete[] d2;
  delete[] d3;
  delete[] d4;
  delete[] m;
}
