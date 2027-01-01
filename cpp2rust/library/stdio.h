// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// fopencookie takes a structure of functions, which the runtime gets one by
// one. Without a namespace.
#include_next <stdio.h>

#if defined __linux__ && defined __USE_GNU && defined _STDIO_H &&              \
    !defined CPP2RUST_LIBRARY_STDIO_H
#define CPP2RUST_LIBRARY_STDIO_H
#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// With the types that the program uses.
typedef ssize_t __cpp2rust_cookie_read(void *, char *, size_t);
typedef ssize_t __cpp2rust_cookie_write(void *, const char *, size_t);
typedef int __cpp2rust_cookie_seek(void *, off_t *, int);
typedef int __cpp2rust_cookie_close(void *);
FILE *__cpp2rust_fopencookie(void *, const char *, __cpp2rust_cookie_read *,
                             __cpp2rust_cookie_write *,
                             __cpp2rust_cookie_seek *,
                             __cpp2rust_cookie_close *);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 30 "stdio.h"
typedef struct {
  __cpp2rust_cookie_read *read;
  __cpp2rust_cookie_write *write;
  __cpp2rust_cookie_seek *seek;
  __cpp2rust_cookie_close *close;
} __cpp2rust_cookie_functions;

static inline FILE *
__cpp2rust_fopencookie_of(void *cookie, const char *mode,
                          __cpp2rust_cookie_functions functions) {
  return __cpp2rust_fopencookie(cookie, mode, functions.read, functions.write,
                                functions.seek, functions.close);
}

#define cookie_io_functions_t __cpp2rust_cookie_functions
#define fopencookie(cookie, mode, ...)                                         \
  __cpp2rust_fopencookie_of(cookie, mode, __VA_ARGS__)
#endif
