// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>

// Of upper.cpp, whose stream buffer the streams of the rules don't have.
void write_upper(std::ostream &out, const char *text);

int main() {
  std::cout << "plain " << 1 << '\n';
  write_upper(std::cout, "loud");
  std::cout << "done" << std::endl;
  return 0;
}
