// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef CPP2RUST_VARIABLES_H
#define CPP2RUST_VARIABLES_H

// A use of a variable of the C library is one of what the function returns.
// This header is included if the program uses one of them.
#ifdef __cplusplus
extern "C" {
#endif
struct in6_addr;
const struct in6_addr *cpp2rust_in6addr_any(void);
const struct in6_addr *cpp2rust_in6addr_loopback(void);
int *cpp2rust_daylight(void);
long *cpp2rust_timezone(void);
char *(*cpp2rust_tzname(void))[2];
int *cpp2rust_signgam(void);
#ifdef __linux__
char **cpp2rust_program_invocation_name(void);
char **cpp2rust_program_invocation_short_name(void);
char *cpp2rust_libc_single_threaded(void);
#endif
#ifdef __cplusplus
}
#endif

#endif
