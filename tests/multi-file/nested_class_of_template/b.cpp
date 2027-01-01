// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "h.h"
void Table::add(int i) { list.add(i); }
int Table::sum() {
  int s = 0;
  for (List<int>::Iter it(&list); it.ok(); it.next())
    s = s * 10 + it.key();
  return s;
}
void Edit::clear() { gone.clear(); }
void Edit::move(int level, std::uint64_t n) {
  int l = level;
  std::uint64_t m = n;
  moved.push_back(std::make_pair(l, m));
  gone.insert(std::make_pair(l, m));
}
