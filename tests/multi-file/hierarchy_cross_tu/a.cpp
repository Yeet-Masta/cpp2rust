// Only b.cpp has classes with data and deletes through the base, but both files
// must translate Shape in the same way.
#include <cassert>

#include "shape.h"

int area_of(const Shape &shape) { return shape.area(); }

int main() {
  Shape *square = make_square(3);
  assert(area_of(*square) == 9);
  delete square;
  assert(use_circle() == 12);
  return 0;
}
