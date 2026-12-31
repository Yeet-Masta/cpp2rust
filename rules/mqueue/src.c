// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifdef __linux__
#include <mqueue.h>

mqd_t (*f1)(const char *, int, ...) = mq_open;

int f2(mqd_t a0, int a1, int a2, unsigned long a3) {
  return __cpp2rust_mq_notify(a0, a1, a2, a3);
}
#endif
