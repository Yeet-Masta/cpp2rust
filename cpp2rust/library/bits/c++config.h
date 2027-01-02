// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The containers that check their use and the parallel algorithms of libstdc++
// have other names than those of the standard library, which the rules know.
#ifndef _CPP2RUST_CXXCONFIG_H
#define _CPP2RUST_CXXCONFIG_H 1

#pragma GCC system_header

#undef _GLIBCXX_DEBUG
#undef _GLIBCXX_DEBUG_PEDANTIC
#undef _GLIBCXX_PARALLEL
#include_next <bits/c++config.h>

#endif
