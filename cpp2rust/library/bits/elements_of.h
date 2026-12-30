// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [range.elementsof]
#ifndef _GLIBCXX_ELEMENTS_OF
#define _GLIBCXX_ELEMENTS_OF

#include <bits/version.h>

#ifdef __glibcxx_generator
#include <bits/memoryfwd.h>
#include <bits/ranges_base.h>
#include <cstddef>

// Not a system header, even if one includes it.
# 18 "bits/elements_of.h"
namespace std {
namespace ranges {
template <range R, class Allocator = allocator<byte>> struct elements_of {
  R range;
  Allocator allocator = Allocator();
};
template <class R, class Allocator = allocator<byte>>
elements_of(R &&, Allocator = Allocator()) -> elements_of<R &&, Allocator>;
} // namespace ranges
} // namespace std
#endif // __glibcxx_generator
#endif // _GLIBCXX_ELEMENTS_OF
