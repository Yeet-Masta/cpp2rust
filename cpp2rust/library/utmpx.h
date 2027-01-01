// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that return an entry, without a namespace.
#ifndef CPP2RUST_LIBRARY_UTMPX_H
#define CPP2RUST_LIBRARY_UTMPX_H

#define getutxent(none) __system_getutxent(none)
#define getutxid(key) __system_getutxid(key)
#define getutxline(key) __system_getutxline(key)
#define pututxline(entry) __system_pututxline(entry)
#include_next <utmpx.h>
#undef getutxent
#undef getutxid
#undef getutxline
#undef pututxline

#include <stddef.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// Calls getutxent, getutxid, getutxline or pututxline, and copies the entry
// that it returns, if any.
int __cpp2rust_utmp(int function, const void *key, void *entry);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 33 "utmpx.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline struct utmpx *getutxent(void) {
  static struct utmpx entry;
  return __cpp2rust_utmp(0, NULL, &entry) ? &entry : NULL;
}

static inline struct utmpx *getutxid(const struct utmpx *key) {
  static struct utmpx entry;
  return __cpp2rust_utmp(1, key, &entry) ? &entry : NULL;
}

static inline struct utmpx *getutxline(const struct utmpx *key) {
  static struct utmpx entry;
  return __cpp2rust_utmp(2, key, &entry) ? &entry : NULL;
}

static inline struct utmpx *pututxline(const struct utmpx *entry) {
  static struct utmpx result;
  return __cpp2rust_utmp(3, entry, &result) ? &result : NULL;
}
#ifdef __cplusplus
}
#endif
#endif
