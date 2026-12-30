// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstdlib>
#include <exception>

struct Object {
  ~Object() { printf("destroyed\n"); }
};

// The exception doesn't leave the function, so the objects of its callers
// aren't destroyed, and the handler isn't executed.
void ends() noexcept { throw 1; }

int main() {
  std::set_terminate([] {
    printf("terminate\n");
    fflush(stdout);
    std::_Exit(0);
  });
  try {
    Object object;
    ends();
  } catch (int) {
    printf("caught\n");
  }
}
