// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Types and variables of a file that is included twice.

#include <cstdio>
#define NAME pool_a
#define LIST "file_included_twice1.inc"
#include "file_included_twice.inc"
#undef NAME
#undef LIST
#define NAME pool_b
#define LIST "file_included_twice2.inc"
#include "file_included_twice.inc"
int main() {
  std::printf("%s %s %s\n", pool_a.str, pool_b.st.str5, pool_b.st.str6);
  std::printf("%d %d %c %c\n", pool_a.total(), pool_b.total(), pool_a_first(),
              pool_b_first());
}
