// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of glibc on vectors of strings, whose buffers they reallocate.
// These are without a namespace.
#ifndef CPP2RUST_LIBRARY_ARGZ_H
#define CPP2RUST_LIBRARY_ARGZ_H

#include <errno.h>
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header
typedef int error_t;

// Not a system header, even if one includes it.
# 18 "argz.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline error_t argz_append(char **argz, size_t *argz_len,
                                  const char *buf, size_t buf_len) {
  if (buf_len == 0) {
    return 0;
  }
  char *grown = (char *)realloc(*argz, *argz_len + buf_len);
  if (!grown) {
    return ENOMEM;
  }
  memcpy(grown + *argz_len, buf, buf_len);
  *argz = grown;
  *argz_len += buf_len;
  return 0;
}

static inline error_t argz_add(char **argz, size_t *argz_len, const char *str) {
  return argz_append(argz, argz_len, str, strlen(str) + 1);
}

static inline error_t argz_create(char *const argv[], char **argz,
                                  size_t *argz_len) {
  *argz = NULL;
  *argz_len = 0;
  for (size_t i = 0; argv[i]; ++i) {
    error_t error = argz_add(argz, argz_len, argv[i]);
    if (error) {
      return error;
    }
  }
  return 0;
}

static inline error_t argz_add_sep(char **argz, size_t *argz_len,
                                   const char *string, int sep) {
  size_t size = strlen(string) + 1;
  if (size == 1) {
    return 0;
  }
  char *grown = (char *)realloc(*argz, *argz_len + size);
  if (!grown) {
    return ENOMEM;
  }
  *argz = grown;
  // Separators in a row, or after the start of the string, are as one.
  size_t len = *argz_len;
  for (size_t i = 0; i < size; ++i) {
    if (string[i] != (char)sep) {
      grown[len++] = string[i];
    } else if (len > *argz_len && grown[len - 1] != '\0') {
      grown[len++] = '\0';
    }
  }
  *argz_len = len;
  return 0;
}

static inline error_t argz_create_sep(const char *string, int sep, char **argz,
                                      size_t *argz_len) {
  *argz = NULL;
  *argz_len = 0;
  size_t size = strlen(string) + 1;
  if (size == 1) {
    return 0;
  }
  char *created = (char *)malloc(size);
  if (!created) {
    return ENOMEM;
  }
  size_t len = 0;
  for (size_t i = 0; i < size; ++i) {
    if (string[i] != (char)sep) {
      created[len++] = string[i];
    } else if (len > 0 && created[len - 1] != '\0') {
      created[len++] = '\0';
    }
  }
  if (len == 0) {
    free(created);
    created = NULL;
  }
  *argz = created;
  *argz_len = len;
  return 0;
}

static inline char *argz_next(const char *argz, size_t argz_len,
                              const char *entry) {
  if (!entry) {
    return argz_len > 0 ? (char *)argz : NULL;
  }
  if (entry < argz + argz_len) {
    entry += strlen(entry) + 1;
  }
  return entry >= argz + argz_len ? NULL : (char *)entry;
}

static inline size_t argz_count(const char *argz, size_t argz_len) {
  size_t count = 0;
  for (size_t i = 0; i < argz_len; i += strlen(argz + i) + 1) {
    ++count;
  }
  return count;
}

static inline void argz_extract(const char *argz, size_t argz_len,
                                char **argv) {
  for (size_t i = 0; i < argz_len; i += strlen(argz + i) + 1) {
    *argv++ = (char *)argz + i;
  }
  *argv = NULL;
}

static inline void argz_stringify(char *argz, size_t argz_len, int sep) {
  for (size_t i = 0; i + 1 < argz_len; ++i) {
    if (argz[i] == '\0') {
      argz[i] = (char)sep;
    }
  }
}

static inline void argz_delete(char **argz, size_t *argz_len, char *entry) {
  if (!entry) {
    return;
  }
  size_t size = strlen(entry) + 1;
  size_t start = (size_t)(entry - *argz);
  *argz_len -= size;
  memmove(entry, entry + size, *argz_len - start);
  if (*argz_len == 0) {
    free(*argz);
    *argz = NULL;
  }
}

static inline error_t argz_insert(char **argz, size_t *argz_len, char *before,
                                  const char *entry) {
  if (!before) {
    return argz_add(argz, argz_len, entry);
  }
  if (before < *argz || before >= *argz + *argz_len) {
    return EINVAL;
  }
  size_t start = (size_t)(before - *argz);
  while (start > 0 && (*argz)[start - 1]) {
    --start;
  }
  size_t size = strlen(entry) + 1;
  char *grown = (char *)realloc(*argz, *argz_len + size);
  if (!grown) {
    return ENOMEM;
  }
  memmove(grown + start + size, grown + start, *argz_len - start);
  memcpy(grown + start, entry, size);
  *argz = grown;
  *argz_len += size;
  return 0;
}

static inline error_t argz_replace(char **argz, size_t *argz_len,
                                   const char *str, const char *with,
                                   unsigned *replace_count) {
  size_t str_len = strlen(str);
  if (str_len == 0) {
    return 0;
  }
  size_t with_len = strlen(with);
  char *replaced = NULL;
  size_t replaced_len = 0;
  unsigned count = 0;
  for (char *entry = NULL; (entry = argz_next(*argz, *argz_len, entry));) {
    char *from = entry;
    for (char *match = NULL; (match = strstr(from, str));) {
      if (argz_append(&replaced, &replaced_len, from, (size_t)(match - from)) ||
          argz_append(&replaced, &replaced_len, with, with_len)) {
        free(replaced);
        return ENOMEM;
      }
      from = match + str_len;
      ++count;
    }
    if (argz_add(&replaced, &replaced_len, from)) {
      free(replaced);
      return ENOMEM;
    }
  }
  if (count == 0) {
    free(replaced);
    return 0;
  }
  free(*argz);
  *argz = replaced;
  *argz_len = replaced_len;
  if (replace_count) {
    *replace_count += count;
  }
  return 0;
}
#ifdef __cplusplus
}
#endif
#endif
