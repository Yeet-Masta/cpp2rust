// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include_next <unistd.h>

#ifndef CPP2RUST_UNISTD_H
#define CPP2RUST_UNISTD_H

// A use of a variable of the C library is one of what the function returns.
#ifdef __cplusplus
extern "C" {
#endif
char **cpp2rust_optarg(void);
int *cpp2rust_optind(void);
int *cpp2rust_opterr(void);
int *cpp2rust_optopt(void);
char ***cpp2rust_environ(void);
#ifdef __cplusplus
}
#endif

#endif
