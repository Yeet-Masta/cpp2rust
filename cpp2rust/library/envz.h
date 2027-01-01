// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of glibc on vectors of the strings of an environment. These are
// without a namespace.
#ifndef CPP2RUST_LIBRARY_ENVZ_H
#define CPP2RUST_LIBRARY_ENVZ_H

#include <argz.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 15 "envz.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline char *envz_entry(const char *envz, size_t envz_len,
                               const char *name) {
  size_t size = strcspn(name, "=");
  for (char *entry = NULL; (entry = argz_next(envz, envz_len, entry));) {
    if (strcspn(entry, "=") == size && memcmp(entry, name, size) == 0) {
      return entry;
    }
  }
  return NULL;
}

static inline char *envz_get(const char *envz, size_t envz_len,
                             const char *name) {
  char *entry = envz_entry(envz, envz_len, name);
  char *value = entry ? strchr(entry, '=') : NULL;
  return value ? value + 1 : NULL;
}

static inline void envz_remove(char **envz, size_t *envz_len,
                               const char *name) {
  argz_delete(envz, envz_len, envz_entry(*envz, *envz_len, name));
}

static inline error_t envz_add(char **envz, size_t *envz_len, const char *name,
                               const char *value) {
  envz_remove(envz, envz_len, name);
  if (!value) {
    return argz_add(envz, envz_len, name);
  }
  size_t start = *envz_len;
  error_t error = argz_append(envz, envz_len, name, strlen(name));
  if (!error) {
    error = argz_append(envz, envz_len, "=", 1);
  }
  if (!error) {
    error = argz_add(envz, envz_len, value);
  }
  if (error) {
    *envz_len = start;
  }
  return error;
}

static inline error_t envz_merge(char **envz, size_t *envz_len,
                                 const char *envz2, size_t envz2_len,
                                 int override) {
  for (char *entry = NULL; (entry = argz_next(envz2, envz2_len, entry));) {
    char *old = envz_entry(*envz, *envz_len, entry);
    if (old && !override) {
      continue;
    }
    argz_delete(envz, envz_len, old);
    error_t error = argz_add(envz, envz_len, entry);
    if (error) {
      return error;
    }
  }
  return 0;
}

// Removes the names without a value.
static inline void envz_strip(char **envz, size_t *envz_len) {
  char *entry = NULL;
  size_t i = 0;
  while (i < *envz_len) {
    entry = *envz + i;
    if (strchr(entry, '=')) {
      i += strlen(entry) + 1;
    } else {
      argz_delete(envz, envz_len, entry);
    }
  }
}
#ifdef __cplusplus
}
#endif
#endif
