// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstdlib>
struct Global {
  const char *name;
  explicit Global(const char *n) : name(n) { std::printf("+%s\n", name); }
  ~Global() { std::printf("-%s\n", name); }
};
static int ready;
Global first("first");
__attribute__((constructor)) static void setup() {
  std::printf("setup %d\n", ready);
  ready = 1;
}
Global second("second");
__attribute__((constructor(200))) void early() { std::puts("early 200"); }
__attribute__((constructor(150))) void earlier() { std::puts("early 150"); }
__attribute__((destructor)) void after1() { std::puts("after 1"); }
__attribute__((destructor)) void after2() { std::puts("after 2"); }
__attribute__((destructor(200))) void last200() { std::puts("last 200"); }
__attribute__((destructor(150))) void last150() { std::puts("last 150"); }
__attribute__((constructor, destructor)) static void both() {
  std::puts("both");
}
int main() {
  std::atexit([] { std::puts("atexit"); });
  std::printf("main %d\n", ready);
}
