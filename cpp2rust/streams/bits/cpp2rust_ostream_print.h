// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [ostream.formatted.print].
#ifndef _CPP2RUST_OSTREAM_PRINT_H
#define _CPP2RUST_OSTREAM_PRINT_H 1

#include <format>

// Not a system header, even if one includes it.
# 13 "bits/cpp2rust_ostream_print.h"
namespace std {
inline void vprint_nonunicode(ostream &stream, string_view format,
                              format_args args) {
  ostream::sentry ok(stream);
  if (ok) {
    string text = std::vformat(stream.getloc(), format, args);
    streamsize size = static_cast<streamsize>(text.size());
    if (stream.rdbuf()->sputn(text.data(), size) != size) {
      stream.setstate(ios_base::badbit);
    }
  }
}
inline void vprint_unicode(ostream &stream, string_view format,
                           format_args args) {
  std::vprint_nonunicode(stream, format, args);
}
template <class... Args>
void print(ostream &stream, format_string<Args...> format, Args &&...args) {
  std::vprint_nonunicode(stream, format.get(), std::make_format_args(args...));
}
template <class... Args>
void println(ostream &stream, format_string<Args...> format, Args &&...args) {
  string line(format.get());
  line.push_back('\n');
  std::vprint_nonunicode(stream, line, std::make_format_args(args...));
}
inline void println(ostream &stream) {
  std::vprint_nonunicode(stream, "\n", std::make_format_args());
}
} // namespace std

#endif
