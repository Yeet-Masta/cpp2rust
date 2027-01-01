// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
__attribute__((weak)) int hook(int x) { return x; }
__attribute__((weak)) int level = 1;
extern "C" __attribute__((weak)) const char *name() { return "default"; }
extern "C" int old_name(int);
extern int shared_alias;
extern int plugin(int) __attribute__((weak));
extern int plugin2(int) __attribute__((weak));
int fast(int x);
static int late(int) __attribute__((weakref("in_b")));
int main() {
  std::printf("%d %d %s\n", hook(1), level, name());
  std::printf("%d %d\n", old_name(4), ++shared_alias);
  if (plugin)
    std::printf("plugin %d\n", plugin(1));
  if (!plugin2)
    std::puts("no plugin2");
  std::printf("%d\n", fast(3) > 0);
  if (late)
    std::printf("late %d\n", late(1));
}
