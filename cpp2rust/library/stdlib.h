// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The random numbers with the state in an object, without a namespace.
#include_next <stdlib.h>

#if defined _STDLIB_H && !defined CPP2RUST_LIBRARY_STDLIB_H &&                 \
    (defined __USE_MISC || defined __USE_XOPEN_EXTENDED)
#define CPP2RUST_LIBRARY_STDLIB_H

#include <errno.h>
#include <stdint.h>

#pragma GCC system_header
#ifdef __USE_MISC

// Not a system header, even if one includes it.
# 19 "stdlib.h"
#ifdef __cplusplus
extern "C" {
// The rules are loaded with headers without exception specifications.
#define __CPP2RUST_NOTHROW __THROW
#else
#define __CPP2RUST_NOTHROW
#endif
// The number before the state has the kind of the generator and the position.
inline int random_r(struct random_data *data,
                    int32_t *result) __CPP2RUST_NOTHROW {
  int32_t *state = data->state;
  if (data->rand_type == 0) {
    state[0] =
        (int32_t)(((uint32_t)state[0] * 1103515245u + 12345u) & 0x7fffffff);
    *result = state[0];
    return 0;
  }
  int32_t *front = data->fptr;
  int32_t *rear = data->rptr;
  uint32_t value = (uint32_t)*front + (uint32_t)*rear;
  *front = (int32_t)value;
  *result = (int32_t)(value >> 1);
  ++front;
  ++rear;
  data->fptr = front >= data->end_ptr ? state : front;
  data->rptr = rear >= data->end_ptr ? state : rear;
  return 0;
}

inline int srandom_r(unsigned seed,
                     struct random_data *data) __CPP2RUST_NOTHROW {
  if (data->rand_type < 0 || data->rand_type > 4) {
    return -1;
  }
  int32_t *state = data->state;
  state[0] = seed == 0 ? 1 : (int32_t)seed;
  if (data->rand_type == 0) {
    return 0;
  }
  long word = state[0];
  int degree = data->rand_deg;
  for (int i = 1; i < degree; ++i) {
    word = 16807 * (word % 127773) - 2836 * (word / 127773);
    if (word < 0) {
      word += 2147483647;
    }
    state[i] = (int32_t)word;
  }
  data->fptr = &state[data->rand_sep];
  data->rptr = &state[0];
  for (int skipped = 0; skipped < degree * 10; ++skipped) {
    int32_t ignored;
    random_r(data, &ignored);
  }
  return 0;
}

inline int initstate_r(unsigned seed, char *memory, size_t size,
                       struct random_data *data) __CPP2RUST_NOTHROW {
  static const int degrees[5] = {0, 7, 15, 31, 63};
  static const int separations[5] = {0, 3, 1, 3, 1};
  if (size < 8) {
    errno = EINVAL;
    return -1;
  }
  int32_t *old = data->state;
  if (old != NULL) {
    old[-1] = data->rand_type == 0
                  ? 0
                  : (int32_t)(5 * (data->rptr - old) + data->rand_type);
  }
  int type = size >= 256   ? 4
             : size >= 128 ? 3
             : size >= 64  ? 2
             : size >= 32  ? 1
                           : 0;
  int32_t *state = (int32_t *)memory + 1;
  data->rand_type = type;
  data->rand_deg = degrees[type];
  data->rand_sep = separations[type];
  data->end_ptr = &state[degrees[type]];
  data->state = state;
  srandom_r(seed, data);
  state[-1] = type == 0 ? 0 : (int32_t)(5 * (data->rptr - state) + type);
  return 0;
}

inline int setstate_r(char *memory,
                      struct random_data *data) __CPP2RUST_NOTHROW {
  static const int degrees[5] = {0, 7, 15, 31, 63};
  static const int separations[5] = {0, 3, 1, 3, 1};
  int32_t *old = data->state;
  old[-1] = data->rand_type == 0
                ? 0
                : (int32_t)(5 * (data->rptr - old) + data->rand_type);
  int32_t *state = (int32_t *)memory + 1;
  int type = state[-1] % 5;
  if (type < 0) {
    errno = EINVAL;
    return -1;
  }
  data->rand_type = type;
  data->rand_deg = degrees[type];
  data->rand_sep = separations[type];
  if (type != 0) {
    int rear = state[-1] / 5;
    data->rptr = &state[rear];
    data->fptr = &state[(rear + separations[type]) % degrees[type]];
  }
  data->state = state;
  data->end_ptr = &state[degrees[type]];
  return 0;
}
#undef __CPP2RUST_NOTHROW
#ifdef __cplusplus
}
#endif
#endif
#endif
