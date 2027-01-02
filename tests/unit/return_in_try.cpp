// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Pointers that are returned in a try block and that its handlers use.
#include <cstdio>
#include <memory>
#include <stdexcept>
#include <string>
static int *pass(int *p, bool fail) {
  if (fail)
    throw std::runtime_error("failed");
  return p;
}
static int *run(int *p, bool fail) {
  try {
    return pass(p, fail);
  } catch (const std::exception &e) {
    printf("%s %d\n", e.what(), *p);
    return p + 1;
  }
}
static std::string text(std::string s, bool fail) {
  const char *c = s.c_str();
  try {
    if (fail)
      throw 1;
    return std::string(c) + "!";
  } catch (...) {
    return s + c;
  }
}
int main() {
  int a[] = {1, 2};
  printf("%d %d\n", *run(a, false), *run(a, true));
  printf("%s %s\n", text("a", false).c_str(), text("b", true).c_str());
}
