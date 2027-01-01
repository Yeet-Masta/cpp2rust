// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The names for large files, which are the same here. Without a namespace.
#include_next <glob.h>

#if defined _GLOB_H && !defined CPP2RUST_LIBRARY_GLOB_H
#define CPP2RUST_LIBRARY_GLOB_H
#if defined __USE_LARGEFILE64 && __WORDSIZE == 64
#define glob64_t glob_t
#define glob64 glob
#define globfree64 globfree
#endif
#endif
