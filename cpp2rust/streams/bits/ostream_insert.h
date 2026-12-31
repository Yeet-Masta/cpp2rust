// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The strings of <string> insert themselves with this.
#ifndef _OSTREAM_INSERT_H
#define _OSTREAM_INSERT_H 1

#include <iosfwd>

#pragma GCC system_header
// Not a system header, even if one includes it.
# 14 "bits/ostream_insert.h"
namespace std {
template <class C, class T>
basic_ostream<C, T> &__ostream_insert(basic_ostream<C, T> &out, const C *chars,
                                      streamsize n) {
  return out.__put_text(chars, n);
}
} // namespace std

#endif
