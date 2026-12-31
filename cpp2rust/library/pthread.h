// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The cleanup handlers, which are those of variables. Without a namespace.
#include_next <pthread.h>

#ifndef CPP2RUST_LIBRARY_PTHREAD_H
#define CPP2RUST_LIBRARY_PTHREAD_H

// Not a system header, even if one includes it.
# 12 "pthread.h"
struct __cpp2rust_cleanup {
  void (*__function)(void *);
  void *__arg;
  int __executes;
};

static inline void __cpp2rust_clean_up(struct __cpp2rust_cleanup *cleanup) {
  if (cleanup->__executes) {
    cleanup->__function(cleanup->__arg);
  }
}

#undef pthread_cleanup_push
#undef pthread_cleanup_pop
#define pthread_cleanup_push(function, arg)                                    \
  do {                                                                         \
  __attribute__((__cleanup__(                                                  \
      __cpp2rust_clean_up))) struct __cpp2rust_cleanup __cleanup = {           \
      (function), (arg), 1}
#define pthread_cleanup_pop(executes)                                          \
  __cleanup.__executes = (executes);                                           \
  }                                                                            \
  while (0)

#endif
