// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [syncstream], without the stream itself, and the manipulators for it.
#ifndef CPP2RUST_STREAMS_SYNCBUF_H
#define CPP2RUST_STREAMS_SYNCBUF_H

#include <ostream>

// Not a system header, even if one includes it.
# 13 "bits/cpp2rust_syncbuf.h"
namespace std {
template <class CharT, class Traits>
class __cpp2rust_syncbuf_base : public basic_streambuf<CharT, Traits> {
public:
  __cpp2rust_syncbuf_base(const __cpp2rust_syncbuf_base &) = delete;
  __cpp2rust_syncbuf_base &operator=(const __cpp2rust_syncbuf_base &) = delete;

  virtual bool emit() = 0;
  void set_emit_on_sync(bool emits) noexcept { emits_on_sync_ = emits; }

protected:
  __cpp2rust_syncbuf_base() : emits_on_sync_(false) {}
  bool emits_on_sync_;
};

template <class C, class T>
basic_ostream<C, T> &emit_on_flush(basic_ostream<C, T> &out) {
  typedef __cpp2rust_syncbuf_base<C, T> Buffer;
  if (Buffer *buffer = dynamic_cast<Buffer *>(out.rdbuf())) {
    buffer->set_emit_on_sync(true);
  }
  return out;
}
template <class C, class T>
basic_ostream<C, T> &noemit_on_flush(basic_ostream<C, T> &out) {
  typedef __cpp2rust_syncbuf_base<C, T> Buffer;
  if (Buffer *buffer = dynamic_cast<Buffer *>(out.rdbuf())) {
    buffer->set_emit_on_sync(false);
  }
  return out;
}
template <class C, class T>
basic_ostream<C, T> &flush_emit(basic_ostream<C, T> &out) {
  typedef __cpp2rust_syncbuf_base<C, T> Buffer;
  out.flush();
  if (Buffer *buffer = dynamic_cast<Buffer *>(out.rdbuf())) {
    if (!buffer->emit()) {
      out.setstate(ios_base::badbit);
    }
  }
  return out;
}
} // namespace std

#endif
