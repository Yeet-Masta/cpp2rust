// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers to the end of an array that come from the array.
#include <cstdio>
#include <iostream>
#include <string>
template <class It> int count(It first, It last) {
  int n = 0;
  while (first != last) {
    ++first;
    ++n;
  }
  return n;
}
int main() {
  const char s[] = "ffasdf88";
  const char *e = *(&s + 1) - 1;
  printf("%d\n", int(e - s));
  printf("%d\n", count<const char *>(s, *(&s + 1) - 1));
  int a[3] = {1, 2, 3};
  printf("%d\n", int(*(&a + 1) - a));
  int *last = *(&a + 1);
  printf("%d\n", last[-1]);
  std::string t(s, *(&s + 1) - 1);
  puts(t.c_str());
  int m[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int (*row)[3] = &m[0] + 1;
  printf("%d %d\n", (*row)[1], *(*(&m[0] + 1) + 2));
}
