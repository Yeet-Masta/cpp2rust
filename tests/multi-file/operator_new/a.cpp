// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Another file replaces the operators.
#include <cstdio>
#include <new>

extern int allocations;

struct Point {
  int x, y;
};

int main() {
  Point *p = new Point{1, 2};
  int *a = new int[3]{4, 5, 6};
  std::printf("%d %d %d\n", p->y, a[2], allocations);
  void *memory = ::operator new(8);
  void *(*function)(std::size_t) = ::operator new;
  void *other = function(8);
  void *array = ::operator new[](16);
  ::operator delete[](array);
  std::printf("%d\n", allocations);
  ::operator delete(memory);
  ::operator delete(other);
  delete p;
  delete[] a;
  std::printf("%d\n", allocations);
}
