// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that return an entry, without a namespace.
#ifndef CPP2RUST_LIBRARY_UTMP_H
#define CPP2RUST_LIBRARY_UTMP_H

#define getutent(none) __system_getutent(none)
#define getutid(key) __system_getutid(key)
#define getutline(key) __system_getutline(key)
#define pututline(entry) __system_pututline(entry)
#define getutent_r(entry, result) __system_getutent_r(entry, result)
#define getutid_r(key, entry, result) __system_getutid_r(key, entry, result)
#define getutline_r(key, entry, result) __system_getutline_r(key, entry, result)
#include_next <utmp.h>
#undef getutent
#undef getutid
#undef getutline
#undef pututline
#undef getutent_r
#undef getutid_r
#undef getutline_r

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
# 39 "utmp.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline struct utmp *getutent(void) {
  static struct utmp entry;
  return __cpp2rust_utmp(0, NULL, &entry) ? &entry : NULL;
}

static inline struct utmp *getutid(const struct utmp *key) {
  static struct utmp entry;
  return __cpp2rust_utmp(1, key, &entry) ? &entry : NULL;
}

static inline struct utmp *getutline(const struct utmp *key) {
  static struct utmp entry;
  return __cpp2rust_utmp(2, key, &entry) ? &entry : NULL;
}

static inline struct utmp *pututline(const struct utmp *entry) {
  static struct utmp result;
  return __cpp2rust_utmp(3, entry, &result) ? &result : NULL;
}

static inline int getutent_r(struct utmp *entry, struct utmp **result) {
  *result = __cpp2rust_utmp(0, NULL, entry) ? entry : NULL;
  return *result ? 0 : -1;
}

static inline int getutid_r(const struct utmp *key, struct utmp *entry,
                            struct utmp **result) {
  *result = __cpp2rust_utmp(1, key, entry) ? entry : NULL;
  return *result ? 0 : -1;
}

static inline int getutline_r(const struct utmp *key, struct utmp *entry,
                              struct utmp **result) {
  *result = __cpp2rust_utmp(2, key, entry) ? entry : NULL;
  return *result ? 0 : -1;
}
#ifdef __cplusplus
}
#endif
#endif
