// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The names for large files, which are the same here. Without a namespace.
#include_next <sys/stat.h>

#if defined _SYS_STAT_H && !defined CPP2RUST_LIBRARY_SYS_STAT_H
#define CPP2RUST_LIBRARY_SYS_STAT_H
#if defined __USE_LARGEFILE64 && __WORDSIZE == 64
#define stat64 stat
#define fstat64 fstat
#define lstat64 lstat
#define fstatat64 fstatat
#endif
#endif
