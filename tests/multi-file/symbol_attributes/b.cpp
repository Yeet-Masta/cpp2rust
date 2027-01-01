// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

int hook(int x) { return x * 10; }
int level = 7;
extern "C" const char *name() { return "strong"; }
static int new_impl(int x) __asm__("new_impl");
static int new_impl(int x) { return x + 1000; }
extern "C" int old_name(int) __attribute__((alias("new_impl")));
extern "C" int in_b(int x) { return x + 5; }
static int counter __asm__("counter") = 41;
extern int shared_alias __attribute__((alias("counter")));
int plugin(int x) { return x - 1; }
__attribute__((target("default"))) int fast(int x) { return x; }
__attribute__((target("avx2"))) int fast(int x) { return x + counter; }
