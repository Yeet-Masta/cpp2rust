// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The names for large files, which are the same here. Without a namespace.
#include_next <ftw.h>
#include <sys/stat.h>

#if defined _FTW_H && !defined CPP2RUST_LIBRARY_FTW_H
#define CPP2RUST_LIBRARY_FTW_H
#if defined __USE_LARGEFILE64 && __WORDSIZE == 64
#define ftw64 ftw
#define nftw64 nftw
#endif
#endif
