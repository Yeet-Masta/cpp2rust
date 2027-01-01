// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <uchar.h>, without a namespace.
#include_next <uchar.h>

#if defined _UCHAR_H && !defined CPP2RUST_LIBRARY_UCHAR_H
#define CPP2RUST_LIBRARY_UCHAR_H

#include <wchar.h>

#pragma GCC system_header
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wstatic-in-inline"
#pragma GCC diagnostic ignored "-Wstatic-local-in-inline"
#pragma GCC diagnostic ignored "-Wc++20-compat"

// Not a system header, even if one includes it.
# 20 "uchar.h"
#ifdef __cplusplus
extern "C" {
// The rules are loaded with headers without exception specifications.
#define __CPP2RUST_NOTHROW __THROW
#else
#define __CPP2RUST_NOTHROW
#endif

inline size_t mbrtoc32(char32_t *to, const char *from, size_t size,
                       mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  wchar_t c = 0;
  size_t length = mbrtowc(&c, from, size, ps == NULL ? &internal : ps);
  if (to != NULL && from != NULL && length <= size) {
    *to = (char32_t)c;
  }
  return length;
}

inline size_t c32rtomb(char *to, char32_t c, mbstate_t *ps) __CPP2RUST_NOTHROW {
  return wcrtomb(to, (wchar_t)c, ps);
}

// Below zero, the count tells that the value has code units to be returned.
inline size_t mbrtoc16(char16_t *to, const char *from, size_t size,
                       mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  if (ps == NULL) {
    ps = &internal;
  }
  if (from == NULL) {
    to = NULL;
    from = "";
    size = 1;
  }
  if (ps->__count < 0) {
    if (to != NULL) {
      *to = (char16_t)ps->__value;
    }
    ps->__count = 0;
    ps->__value = 0;
    return (size_t)-3;
  }
  wchar_t c = 0;
  size_t length = mbrtowc(&c, from, size, ps);
  if (length > size) {
    return length;
  }
  unsigned int unit = (unsigned int)c;
  if (unit > 0xffff) {
    ps->__count = -1;
    ps->__value = 0xdc00 + (unit & 0x3ff);
    unit = 0xd7c0 + (unit >> 10);
  }
  if (to != NULL) {
    *to = (char16_t)unit;
  }
  return length;
}

inline size_t c16rtomb(char *to, char16_t c, mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  if (ps == NULL) {
    ps = &internal;
  }
  if (to == NULL) {
    ps->__count = 0;
    ps->__value = 0;
    return 1;
  }
  unsigned int unit = c;
  if (ps->__count != 0) {
    // The second one of a pair.
    if (unit < 0xdc00 || unit > 0xdfff) {
      return wcrtomb(to, (wchar_t)0xd800, NULL);
    }
    unit = 0x10000 + ((ps->__value - 0xd800) << 10) + (unit - 0xdc00);
  } else if (unit >= 0xd800 && unit <= 0xdbff) {
    ps->__count = 1;
    ps->__value = unit;
    return 0;
  }
  return wcrtomb(to, (wchar_t)unit, ps);
}

#if __GLIBC_USE(ISOC2X) || defined __cpp_char8_t
inline size_t mbrtoc8(char8_t *to, const char *from, size_t size,
                      mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  if (ps == NULL) {
    ps = &internal;
  }
  if (from == NULL) {
    to = NULL;
    from = "";
    size = 1;
  }
  if (ps->__count < 0) {
    if (to != NULL) {
      *to = (char8_t)(ps->__value & 0xff);
    }
    ps->__value >>= 8;
    ++ps->__count;
    return (size_t)-3;
  }
  wchar_t c = 0;
  size_t length = mbrtowc(&c, from, size, ps);
  if (length > size) {
    return length;
  }
  unsigned int unit = (unsigned int)c;
  if (unit >= 0x80) {
    // The units after the first one, the next of which is the lowest byte.
    int more = unit < 0x800 ? 1 : unit < 0x10000 ? 2 : 3;
    unsigned int rest = 0;
    for (int i = 0; i < more; ++i) {
      rest = rest << 8 | 0x80 | (unit & 0x3f);
      unit >>= 6;
    }
    ps->__count = -more;
    ps->__value = rest;
    unit |= more == 1 ? 0xc0 : more == 2 ? 0xe0 : 0xf0;
  }
  if (to != NULL) {
    *to = (char8_t)unit;
  }
  return length;
}

// The count is that of the units that are missing.
inline size_t c8rtomb(char *to, char8_t c, mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  if (ps == NULL) {
    ps = &internal;
  }
  if (to == NULL) {
    ps->__count = 0;
    ps->__value = 0;
    return 1;
  }
  unsigned int unit = c;
  int missing = ps->__count;
  if (missing > 0) {
    unsigned int value = ps->__value << 6 | (unit & 0x3f);
    // Not a character: a surrogate, one that is too long, or above the last.
    if ((unit & 0xc0) != 0x80 ||
        (missing == 2 && ps->__value < 0x10 &&
         (value < 0x20 || value >> 5 == 0x1b)) ||
        (missing == 3 && (value < 0x10 || value > 0x10f))) {
      return wcrtomb(to, (wchar_t)0xd800, NULL);
    }
    ps->__value = value;
    ps->__count = missing - 1;
    if (missing > 1) {
      return 0;
    }
    return wcrtomb(to, (wchar_t)value, ps);
  }
  if (unit < 0x80) {
    return wcrtomb(to, (wchar_t)unit, ps);
  }
  if (unit < 0xc2 || unit > 0xf4) {
    return wcrtomb(to, (wchar_t)0xd800, NULL);
  }
  ps->__count = unit < 0xe0 ? 1 : unit < 0xf0 ? 2 : 3;
  ps->__value = unit & (0x3fu >> ps->__count);
  return 0;
}
#endif

#undef __CPP2RUST_NOTHROW
#ifdef __cplusplus
}
#endif
#pragma GCC diagnostic pop
#endif
