// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdlib>
#include <new>

int allocations = 0;

void *operator new(std::size_t size) {
  ++allocations;
  return std::malloc(size);
}

void operator delete(void *ptr) noexcept {
  --allocations;
  std::free(ptr);
}
