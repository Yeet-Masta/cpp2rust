// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The names for large files, which are the same here, and scandirat. Without a
// namespace.
#include_next <dirent.h>

#if defined _DIRENT_H && !defined CPP2RUST_LIBRARY_DIRENT_H
#define CPP2RUST_LIBRARY_DIRENT_H
#if defined __USE_LARGEFILE64 && __WORDSIZE == 64
#define dirent64 dirent
#define readdir64 readdir
#define readdir64_r readdir_r
#define scandir64 scandir
#define scandirat64 scandirat
#define alphasort64 alphasort
#define versionsort64 versionsort
#endif

#if defined __USE_GNU && defined __linux__
#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
extern int openat(int, const char *, int, ...);
extern int close(int);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 33 "dirent.h"
static inline int __cpp2rust_scandirat(int fd, const char *name,
                                       struct dirent ***list,
                                       int (*filter)(const struct dirent *),
                                       int (*compare)(const struct dirent **,
                                                      const struct dirent **)) {
  // O_RDONLY | O_DIRECTORY | O_CLOEXEC
  int dir = openat(fd, name, 02200000);
  if (dir < 0) {
    return -1;
  }
  char path[32] = "/proc/self/fd/";
  int end = 14;
  for (int rest = dir; rest != 0 || end == 14; rest /= 10) {
    ++end;
  }
  path[end] = 0;
  for (int rest = dir; end > 14; rest /= 10) {
    path[--end] = (char)('0' + rest % 10);
  }
  int count = scandir(path, list, filter, compare);
  close(dir);
  return count;
}
#define scandirat(fd, name, list, filter, compare)                             \
  __cpp2rust_scandirat(fd, name, list, filter, compare)
#endif
#endif
