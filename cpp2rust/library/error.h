// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <error.h>, whose state is in variables of the C library.
// Without a namespace.
#ifndef CPP2RUST_LIBRARY_ERROR_H
#define CPP2RUST_LIBRARY_ERROR_H

#define error __system_error
#define error_at_line __system_error_at_line
#include_next <error.h>
#undef error
#undef error_at_line

#include <errno.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define error_print_progname __cpp2rust_error_print_progname
#define error_message_count __cpp2rust_error_message_count
#define error_one_per_line __cpp2rust_error_one_per_line

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
extern char *program_invocation_name;
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 36 "error.h"
#ifdef __cplusplus
extern "C" {
#endif
__attribute__((weak)) void (*error_print_progname)(void);
__attribute__((weak)) unsigned int error_message_count;
__attribute__((weak)) int error_one_per_line;

static inline void __cpp2rust_error_message(int status, int error_number,
                                            const char *format, va_list args) {
  vfprintf(stderr, format, args);
  ++error_message_count;
  if (error_number != 0) {
    fprintf(stderr, ": %s", strerror(error_number));
  }
  putc('\n', stderr);
  fflush(stderr);
  if (status != 0) {
    exit(status);
  }
}

__attribute__((format(printf, 3, 4))) static inline void
error(int status, int error_number, const char *format, ...) {
  fflush(stdout);
  if (error_print_progname != NULL) {
    error_print_progname();
  } else {
    fprintf(stderr, "%s: ", program_invocation_name);
  }
  va_list args;
  va_start(args, format);
  __cpp2rust_error_message(status, error_number, format, args);
  va_end(args);
}

__attribute__((format(printf, 5, 6))) static inline void
error_at_line(int status, int error_number, const char *file, unsigned int line,
              const char *format, ...) {
  static const char *last_file;
  static unsigned int last_line;
  if (error_one_per_line) {
    if (last_line == line &&
        (file == last_file ||
         (file != NULL && last_file != NULL && strcmp(last_file, file) == 0))) {
      return;
    }
    last_file = file;
    last_line = line;
  }
  fflush(stdout);
  if (error_print_progname != NULL) {
    error_print_progname();
  } else {
    fprintf(stderr, "%s:", program_invocation_name);
  }
  if (file != NULL) {
    fprintf(stderr, "%s:%u: ", file, line);
  } else {
    fputc(' ', stderr);
  }
  va_list args;
  va_start(args, format);
  __cpp2rust_error_message(status, error_number, format, args);
  va_end(args);
}
#ifdef __cplusplus
}
#endif
#endif
