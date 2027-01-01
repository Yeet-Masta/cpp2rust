// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The hash tables of the program, without a namespace.
#ifndef CPP2RUST_LIBRARY_SEARCH_H
#define CPP2RUST_LIBRARY_SEARCH_H

#define hsearch_data __system_hsearch_data
#define hcreate_r __system_hcreate_r
#define hdestroy_r __system_hdestroy_r
#define hsearch_r __system_hsearch_r
#include_next <search.h>
#undef hsearch_data
#undef hcreate_r
#undef hdestroy_r
#undef hsearch_r

#include <errno.h>
#include <stddef.h>
#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
extern void *calloc(size_t, size_t) __THROW;
extern void free(void *) __THROW;
extern int strcmp(const char *, const char *) __THROW __attribute_pure__;
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 33 "search.h"
#ifdef __USE_GNU
#ifdef __cplusplus
extern "C" {
#endif
struct __cpp2rust_hash_entry {
  int is_used;
  ENTRY entry;
};

struct hsearch_data {
  struct __cpp2rust_hash_entry *table;
  unsigned int size;
  unsigned int filled;
};

// The size is the next prime number, as in glibc.
static inline int hcreate_r(size_t count, struct hsearch_data *table) {
  if (table == NULL) {
    errno = EINVAL;
    return 0;
  }
  if (table->table != NULL) {
    return 0;
  }
  if (count < 3) {
    count = 3;
  }
  for (count |= 1;; count += 2) {
    size_t divisor = 3;
    while (divisor * divisor <= count && count % divisor != 0) {
      divisor += 2;
    }
    if (divisor * divisor > count) {
      break;
    }
  }
  if (count > 0xffffffff) {
    errno = ENOMEM;
    return 0;
  }
  table->table = (struct __cpp2rust_hash_entry *)calloc(
      count, sizeof(struct __cpp2rust_hash_entry));
  if (table->table == NULL) {
    return 0;
  }
  table->size = (unsigned int)count;
  table->filled = 0;
  return 1;
}

static inline void hdestroy_r(struct hsearch_data *table) {
  if (table == NULL) {
    errno = EINVAL;
    return;
  }
  free(table->table);
  table->table = NULL;
}

static inline int hsearch_r(ENTRY item, ACTION action, ENTRY **result,
                            struct hsearch_data *table) {
  unsigned int hash = 0;
  for (const char *c = item.key; *c != 0; ++c) {
    hash = hash * 31 + (unsigned char)*c;
  }
  unsigned int index = hash % table->size;
  for (unsigned int i = 0; i < table->size; ++i) {
    struct __cpp2rust_hash_entry *entry = &table->table[index];
    if (!entry->is_used) {
      break;
    }
    if (strcmp(entry->entry.key, item.key) == 0) {
      *result = &entry->entry;
      return 1;
    }
    index = index + 1 == table->size ? 0 : index + 1;
  }
  *result = NULL;
  if (action != ENTER) {
    errno = ESRCH;
    return 0;
  }
  if (table->filled == table->size) {
    errno = ENOMEM;
    return 0;
  }
  ++table->filled;
  table->table[index].is_used = 1;
  table->table[index].entry = item;
  *result = &table->table[index].entry;
  return 1;
}
#ifdef __cplusplus
}
#endif
#endif
#endif
