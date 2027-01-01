// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The catalogs of messages, which are read from the files that gencat makes.
// These are without a namespace.
#ifndef CPP2RUST_LIBRARY_NL_TYPES_H
#define CPP2RUST_LIBRARY_NL_TYPES_H

#include <errno.h>
#include <locale.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header
#define NL_SETD 1
#define NL_CAT_LOCALE 1
typedef void *nl_catd;
typedef int nl_item;

// Not a system header, even if one includes it.
# 23 "nl_types.h"
struct __cpp2rust_catalog {
  // The numbers of the header, without the magic one, and of the table.
  unsigned __width;
  unsigned __depth;
  unsigned *__table;
  char *__strings;
};

static inline struct __cpp2rust_catalog *
__cpp2rust_read_catalog(const char *path) {
  FILE *file = fopen(path, "rb");
  if (!file) {
    return NULL;
  }
  struct __cpp2rust_catalog *catalog = NULL;
  unsigned header[3];
  if (fread(header, sizeof header[0], 3, file) == 3 &&
      header[0] == 0x960408de && header[1] > 0 && header[2] > 0 &&
      header[1] < 1 << 20 && header[2] < 1 << 10) {
    // The table has a copy for each byte order.
    size_t count = (size_t)header[1] * header[2] * 3;
    long strings = 12 + (long)count * 4 * 2;
    fseek(file, 0, SEEK_END);
    long size = ftell(file) - strings;
    fseek(file, 12, SEEK_SET);
    if (size > 0) {
      catalog = (struct __cpp2rust_catalog *)malloc(
          sizeof(struct __cpp2rust_catalog));
      catalog->__width = header[1];
      catalog->__depth = header[2];
      catalog->__table = (unsigned *)malloc(count * sizeof(unsigned));
      catalog->__strings = (char *)malloc((size_t)size);
      if (fread(catalog->__table, sizeof(unsigned), count, file) != count ||
          fseek(file, strings, SEEK_SET) ||
          fread(catalog->__strings, 1, (size_t)size, file) != (size_t)size) {
        free(catalog->__table);
        free(catalog->__strings);
        free(catalog);
        catalog = NULL;
      }
    }
  }
  fclose(file);
  if (!catalog) {
    errno = EINVAL;
  }
  return catalog;
}

// The path for the name from one pattern of NLSPATH.
static inline void __cpp2rust_catalog_path(char *path, size_t size,
                                           const char *pattern, size_t length,
                                           const char *name,
                                           const char *locale) {
  size_t end = 0;
  for (size_t i = 0; i < length && end + 1 < size; ++i) {
    const char *part = NULL;
    size_t count = 0;
    if (pattern[i] == '%' && i + 1 < length) {
      ++i;
      if (pattern[i] == 'N') {
        part = name;
        count = strlen(name);
      } else if (pattern[i] == 'L') {
        part = locale;
        count = strlen(locale);
      } else if (pattern[i] == 'l') {
        part = locale;
        count = strcspn(locale, "_.@");
      } else if (pattern[i] == 't') {
        part = strchr(locale, '_');
        part = part ? part + 1 : "";
        count = strcspn(part, ".@");
      } else if (pattern[i] == 'c') {
        part = strchr(locale, '.');
        part = part ? part + 1 : "";
        count = strcspn(part, "@");
      } else {
        part = pattern + i;
        count = 1;
      }
    } else {
      part = pattern + i;
      count = 1;
    }
    if (count > size - 1 - end) {
      count = size - 1 - end;
    }
    memcpy(path + end, part, count);
    end += count;
  }
  path[end] = '\0';
}

#ifdef __cplusplus
extern "C" {
#endif
static inline nl_catd catopen(const char *name, int flag) {
  if (strchr(name, '/')) {
    struct __cpp2rust_catalog *catalog = __cpp2rust_read_catalog(name);
    return catalog ? (nl_catd)catalog : (nl_catd)-1;
  }
  const char *locale =
      flag == NL_CAT_LOCALE ? setlocale(LC_MESSAGES, NULL) : getenv("LANG");
  if (!locale || !*locale) {
    locale = "C";
  }
  const char *paths = getenv("NLSPATH");
  if (!paths) {
    paths = "/usr/share/locale/%L/%N:/usr/share/locale/%L/LC_MESSAGES/%N:"
            "/usr/share/locale/%l/%N:/usr/share/locale/%l/LC_MESSAGES/%N";
  }
  while (*paths) {
    size_t length = strcspn(paths, ":");
    char path[4096];
    __cpp2rust_catalog_path(path, sizeof path, length ? paths : "%N",
                            length ? length : 2, name, locale);
    struct __cpp2rust_catalog *catalog = __cpp2rust_read_catalog(path);
    if (catalog) {
      return (nl_catd)catalog;
    }
    paths += length + (paths[length] == ':');
  }
  errno = ENOENT;
  return (nl_catd)-1;
}

static inline char *catgets(nl_catd descriptor, int set, int message,
                            const char *string) {
  if (!descriptor || descriptor == (nl_catd)-1 || set < 1 || message < 0) {
    errno = EBADF;
    return (char *)string;
  }
  struct __cpp2rust_catalog *catalog = (struct __cpp2rust_catalog *)descriptor;
  // The sets start at 1 and are kept one higher.
  unsigned key = (unsigned)set + 1;
  size_t idx = (size_t)((key * (unsigned)message) % catalog->__width) * 3;
  for (unsigned i = 0; i < catalog->__depth; ++i) {
    if (catalog->__table[idx] == key &&
        catalog->__table[idx + 1] == (unsigned)message) {
      return catalog->__strings + catalog->__table[idx + 2];
    }
    idx += (size_t)catalog->__width * 3;
  }
  errno = ENOMSG;
  return (char *)string;
}

static inline int catclose(nl_catd descriptor) {
  if (!descriptor || descriptor == (nl_catd)-1) {
    errno = EBADF;
    return -1;
  }
  struct __cpp2rust_catalog *catalog = (struct __cpp2rust_catalog *)descriptor;
  free(catalog->__table);
  free(catalog->__strings);
  free(catalog);
  return 0;
}
#ifdef __cplusplus
}
#endif
#endif
