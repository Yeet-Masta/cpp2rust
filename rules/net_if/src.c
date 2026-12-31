// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <net/if.h>
#include <wordexp.h>

unsigned int f1(const char *ifname) { return if_nametoindex(ifname); }

unsigned f2(int a0) { return __cpp2rust_interface(a0); }

int f3(const char *a0, int a1) { return __cpp2rust_wordexp(a0, a1); }

const char *f4(void) { return __cpp2rust_next_word(); }
