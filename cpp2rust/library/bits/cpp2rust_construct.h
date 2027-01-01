// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// How the classes that keep a value in a union start its lifetime.
#ifndef CPP2RUST_LIBRARY_CONSTRUCT
#define CPP2RUST_LIBRARY_CONSTRUCT

#include <bits/stl_construct.h>
#include <new>
#include <utility>

// Not a system header, even if one includes it.
# 15 "bits/cpp2rust_construct.h"
namespace std {
template <class T, class... Args>
_GLIBCXX20_CONSTEXPR void __cpp2rust_construct(T &object, Args &&...args) {
#if __cplusplus >= 202002L
  std::construct_at(std::__addressof(object), std::forward<Args>(args)...);
#else
  ::new (static_cast<void *>(std::__addressof(object)))
      T(std::forward<Args>(args)...);
#endif
}
} // namespace std
#endif
