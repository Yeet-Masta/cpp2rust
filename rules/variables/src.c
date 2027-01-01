// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <cpp2rust_variables.h>
#include <netinet/in.h>

const struct in6_addr *f1(void) { return cpp2rust_in6addr_any(); }

const struct in6_addr *f2(void) { return cpp2rust_in6addr_loopback(); }

int *f3(void) { return cpp2rust_daylight(); }

long *f4(void) { return cpp2rust_timezone(); }

char *(*f5(void))[2] { return cpp2rust_tzname(); }

int *f6(void) { return cpp2rust_signgam(); }

#ifdef __GLIBC__
char **f7(void) { return cpp2rust_program_invocation_name(); }

char **f8(void) { return cpp2rust_program_invocation_short_name(); }

char *f9(void) { return cpp2rust_libc_single_threaded(); }
#endif
