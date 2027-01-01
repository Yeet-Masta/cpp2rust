// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <wchar.h> that have no translation rule, see rules/cwchar.
// These are without a namespace.
#include_next <wchar.h>

#if defined _WCHAR_H && !defined CPP2RUST_LIBRARY_WCHAR_H
#define CPP2RUST_LIBRARY_WCHAR_H

#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// The character of the count bytes, of which the first one is the lowest of
// the integer, or -1 (EILSEQ), or -2 if they are the start of one.
int __cpp2rust_decode(unsigned int bytes, int count);
// The bytes, in the same way, and above the lowest 32 bits their count, or -1
// (EILSEQ).
long __cpp2rust_encode(wchar_t c);
int __cpp2rust_wcwidth(wchar_t c);
wint_t towlower(wint_t c) __THROW;
#ifdef __USE_GNU
extern locale_t uselocale(locale_t) __THROW;
#endif
#ifdef __cplusplus
}
#endif

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wstatic-in-inline"
#pragma GCC diagnostic ignored "-Wstatic-local-in-inline"
#pragma GCC diagnostic ignored "-Wcast-qual"

// Not a system header, even if one includes it.
# 43 "wchar.h"
#ifdef __cplusplus
extern "C" {
// The rules are loaded with headers without exception specifications.
#define __CPP2RUST_NOTHROW __THROW
#else
#define __CPP2RUST_NOTHROW
#endif

inline int mbsinit(const mbstate_t *ps) __CPP2RUST_NOTHROW {
  return ps == NULL || ps->__count == 0;
}

inline size_t mbrtowc(wchar_t *to, const char *from, size_t size,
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
  for (size_t i = 0; i < size; ++i) {
    ps->__value |= (unsigned int)(unsigned char)from[i] << (8 * ps->__count);
    ++ps->__count;
    int c = __cpp2rust_decode(ps->__value, ps->__count);
    if (c != -2) {
      ps->__count = 0;
      ps->__value = 0;
      if (c == -1) {
        return (size_t)-1;
      }
      if (to != NULL) {
        *to = c;
      }
      return c == 0 ? 0 : i + 1;
    }
  }
  return (size_t)-2;
}

inline size_t mbrlen(const char *from, size_t size,
                     mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  return mbrtowc(NULL, from, size, ps == NULL ? &internal : ps);
}

inline size_t wcrtomb(char *to, wchar_t c, mbstate_t *ps) __CPP2RUST_NOTHROW {
  if (ps != NULL) {
    ps->__count = 0;
    ps->__value = 0;
  }
  if (to == NULL) {
    return 1;
  }
  long bytes = __cpp2rust_encode(c);
  if (bytes < 0) {
    return (size_t)-1;
  }
  size_t count = (size_t)(bytes >> 32);
  for (size_t i = 0; i < count; ++i) {
    to[i] = (char)(bytes >> (8 * i) & 0xff);
  }
  return count;
}

inline size_t mbsnrtowcs(wchar_t *to, const char **from, size_t bytes,
                         size_t size, mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  if (ps == NULL) {
    ps = &internal;
  }
  mbstate_t state = *ps;
  const char *next = *from;
  size_t count = 0;
  while (to == NULL || count < size) {
    wchar_t c = 0;
    size_t length = mbrtowc(&c, next, bytes, &state);
    if (length == (size_t)-1) {
      if (to != NULL) {
        *from = next;
      }
      return (size_t)-1;
    }
    if (length == (size_t)-2) {
      next += bytes;
      break;
    }
    if (to != NULL) {
      to[count] = c;
    }
    if (length == 0) {
      next = NULL;
      break;
    }
    next += length;
    bytes -= length;
    ++count;
  }
  if (to != NULL) {
    *from = next;
    *ps = state;
  }
  return count;
}

inline size_t mbsrtowcs(wchar_t *to, const char **from, size_t size,
                        mbstate_t *ps) __CPP2RUST_NOTHROW {
  static mbstate_t internal;
  return mbsnrtowcs(to, from, strlen(*from) + 1, size,
                    ps == NULL ? &internal : ps);
}

inline size_t wcsnrtombs(char *to, const wchar_t **from, size_t characters,
                         size_t size, mbstate_t *ps) __CPP2RUST_NOTHROW {
  const wchar_t *next = *from;
  size_t count = 0;
  while (characters > 0) {
    char bytes[8];
    size_t length = wcrtomb(bytes, *next, ps);
    if (length == (size_t)-1) {
      if (to != NULL) {
        *from = next;
      }
      return (size_t)-1;
    }
    if (to != NULL) {
      if (count + length > size) {
        break;
      }
      memcpy(to + count, bytes, length);
    }
    if (*next == L'\0') {
      next = NULL;
      break;
    }
    count += length;
    ++next;
    --characters;
  }
  if (to != NULL) {
    *from = next;
  }
  return count;
}

inline size_t wcsrtombs(char *to, const wchar_t **from, size_t size,
                        mbstate_t *ps) __CPP2RUST_NOTHROW {
  return wcsnrtombs(to, from, (size_t)-1, size, ps);
}

inline wchar_t *wcstok(wchar_t *string, const wchar_t *delimiters,
                       wchar_t **next) __CPP2RUST_NOTHROW {
  if (string == NULL) {
    string = *next;
  }
  if (string == NULL) {
    return NULL;
  }
  string += wcsspn(string, delimiters);
  if (*string == L'\0') {
    *next = NULL;
    return NULL;
  }
  wchar_t *end = string + wcscspn(string, delimiters);
  if (*end == L'\0') {
    *next = NULL;
  } else {
    *end = L'\0';
    *next = end + 1;
  }
  return string;
}

inline int wcscoll(const wchar_t *a, const wchar_t *b) __CPP2RUST_NOTHROW {
  return wcscmp(a, b);
}

inline size_t wcsxfrm(wchar_t *to, const wchar_t *from,
                      size_t size) __CPP2RUST_NOTHROW {
  size_t length = wcslen(from);
  if (length < size) {
    wcscpy(to, from);
  }
  return length;
}

inline wint_t getwc(FILE *file) { return fgetwc(file); }

inline wint_t getwchar(void) { return fgetwc(stdin); }

inline wchar_t *fgetws(wchar_t *to, int size, FILE *file) {
  int count = 0;
  while (count < size - 1) {
    wint_t c = fgetwc(file);
    if (c == WEOF) {
      if (count == 0 || ferror(file)) {
        return NULL;
      }
      break;
    }
    to[count] = (wchar_t)c;
    ++count;
    if (c == L'\n') {
      break;
    }
  }
  if (size <= 0) {
    return NULL;
  }
  to[count] = L'\0';
  return to;
}

// Every stream can be read and written both ways.
inline int fwide(FILE *file, int mode) __CPP2RUST_NOTHROW {
  (void)file;
  return mode;
}

inline long double wcstold(const wchar_t *string,
                           wchar_t **end) __CPP2RUST_NOTHROW {
  return wcstod(string, end);
}

#ifdef __USE_GNU
inline wchar_t *wcschrnul(const wchar_t *string, wchar_t c) __CPP2RUST_NOTHROW {
  while (*string != 0 && *string != c) {
    ++string;
  }
  return (wchar_t *)string;
}

// These read a number with the locale.
#define __CPP2RUST_WITH_LOCALE(type, name, params, call)                       \
  inline type name params __CPP2RUST_NOTHROW {                                 \
    locale_t old = uselocale(locale);                                          \
    type result = call;                                                        \
    uselocale(old);                                                            \
    return result;                                                             \
  }
__CPP2RUST_WITH_LOCALE(long, wcstol_l,
                       (const wchar_t *string, wchar_t **end, int base,
                        locale_t locale),
                       wcstol(string, end, base))
__CPP2RUST_WITH_LOCALE(unsigned long, wcstoul_l,
                       (const wchar_t *string, wchar_t **end, int base,
                        locale_t locale),
                       wcstoul(string, end, base))
__CPP2RUST_WITH_LOCALE(long long, wcstoll_l,
                       (const wchar_t *string, wchar_t **end, int base,
                        locale_t locale),
                       wcstoll(string, end, base))
__CPP2RUST_WITH_LOCALE(unsigned long long, wcstoull_l,
                       (const wchar_t *string, wchar_t **end, int base,
                        locale_t locale),
                       wcstoull(string, end, base))
__CPP2RUST_WITH_LOCALE(double, wcstod_l,
                       (const wchar_t *string, wchar_t **end, locale_t locale),
                       wcstod(string, end))
__CPP2RUST_WITH_LOCALE(float, wcstof_l,
                       (const wchar_t *string, wchar_t **end, locale_t locale),
                       wcstof(string, end))
__CPP2RUST_WITH_LOCALE(long double, wcstold_l,
                       (const wchar_t *string, wchar_t **end, locale_t locale),
                       wcstold(string, end))
#endif

// The string as a multibyte one, to be freed.
inline char *__cpp2rust_narrow(const wchar_t *from) __CPP2RUST_NOTHROW {
  const wchar_t *next = from;
  mbstate_t state = {0, 0};
  size_t size = wcsrtombs(NULL, &next, 0, &state);
  if (size == (size_t)-1) {
    return NULL;
  }
  char *to = (char *)malloc(size + 1);
  next = from;
  wcsrtombs(to, &next, size + 1, &state);
  return to;
}

inline size_t wcsftime(wchar_t *to, size_t size, const wchar_t *format,
                       const struct tm *time) __CPP2RUST_NOTHROW {
  char *narrow = __cpp2rust_narrow(format);
  if (narrow == NULL) {
    return 0;
  }
  char *bytes = (char *)malloc(size * 4 + 1);
  size_t length = 0;
  if (strftime(bytes, size * 4 + 1, narrow, time) != 0) {
    const char *next = bytes;
    mbstate_t state = {0, 0};
    length = mbsrtowcs(to, &next, size, &state);
    if (next != NULL) {
      length = 0;
    }
  }
  free(bytes);
  free(narrow);
  return length;
}

#ifdef __USE_GNU
__CPP2RUST_WITH_LOCALE(size_t, wcsftime_l,
                       (wchar_t * to, size_t size, const wchar_t *format,
                        const struct tm *time, locale_t locale),
                       wcsftime(to, size, format, time))
#undef __CPP2RUST_WITH_LOCALE
#endif

inline int vfwprintf(FILE *file, const wchar_t *format, va_list args) {
  char *narrow = __cpp2rust_narrow(format);
  if (narrow == NULL) {
    return -1;
  }
  va_list copy;
  va_copy(copy, args);
  int size = vsnprintf(NULL, 0, narrow, copy);
  va_end(copy);
  int count = -1;
  if (size >= 0) {
    char *bytes = (char *)malloc((size_t)size + 1);
    vsnprintf(bytes, (size_t)size + 1, narrow, args);
    const char *next = bytes;
    mbstate_t state = {0, 0};
    wchar_t *wide = (wchar_t *)malloc(((size_t)size + 1) * sizeof(wchar_t));
    count = (int)mbsrtowcs(wide, &next, (size_t)size + 1, &state);
    if (count >= 0 && fputws(wide, file) < 0) {
      count = -1;
    }
    free(wide);
    free(bytes);
  }
  free(narrow);
  return count;
}

inline int vwprintf(const wchar_t *format, va_list args) {
  return vfwprintf(stdout, format, args);
}

inline int vswprintf(wchar_t *to, size_t size, const wchar_t *format,
                     va_list args) __CPP2RUST_NOTHROW {
  char *narrow = __cpp2rust_narrow(format);
  if (narrow == NULL) {
    return -1;
  }
  va_list copy;
  va_copy(copy, args);
  int length = vsnprintf(NULL, 0, narrow, copy);
  va_end(copy);
  int count = -1;
  if (length >= 0) {
    char *bytes = (char *)malloc((size_t)length + 1);
    vsnprintf(bytes, (size_t)length + 1, narrow, args);
    const char *next = bytes;
    mbstate_t state = {0, 0};
    count = (int)mbsrtowcs(to, &next, size, &state);
    if (next != NULL) {
      if (size > 0) {
        to[size - 1] = L'\0';
      }
      count = -1;
    }
    free(bytes);
  }
  free(narrow);
  return count;
}

inline int vfwscanf(FILE *file, const wchar_t *format, va_list args) {
  char *narrow = __cpp2rust_narrow(format);
  int count = narrow == NULL ? -1 : vfscanf(file, narrow, args);
  free(narrow);
  return count;
}

inline int vwscanf(const wchar_t *format, va_list args) {
  return vfwscanf(stdin, format, args);
}

inline int vswscanf(const wchar_t *string, const wchar_t *format,
                    va_list args) __CPP2RUST_NOTHROW {
  char *bytes = __cpp2rust_narrow(string);
  char *narrow = __cpp2rust_narrow(format);
  int count =
      bytes == NULL || narrow == NULL ? -1 : vsscanf(bytes, narrow, args);
  free(bytes);
  free(narrow);
  return count;
}

inline int fwscanf(FILE *file, const wchar_t *format, ...) {
  va_list args;
  va_start(args, format);
  int count = vfwscanf(file, format, args);
  va_end(args);
  return count;
}

inline int wscanf(const wchar_t *format, ...) {
  va_list args;
  va_start(args, format);
  int count = vfwscanf(stdin, format, args);
  va_end(args);
  return count;
}

inline int swscanf(const wchar_t *string, const wchar_t *format,
                   ...) __CPP2RUST_NOTHROW {
  va_list args;
  va_start(args, format);
  int count = vswscanf(string, format, args);
  va_end(args);
  return count;
}

#ifdef __USE_XOPEN2K8
inline size_t wcsnlen(const wchar_t *string, size_t size) __CPP2RUST_NOTHROW {
  size_t length = 0;
  while (length < size && string[length] != L'\0') {
    ++length;
  }
  return length;
}

inline wchar_t *wcpcpy(wchar_t *to, const wchar_t *from) __CPP2RUST_NOTHROW {
  return wcscpy(to, from) + wcslen(from);
}

inline wchar_t *wcpncpy(wchar_t *to, const wchar_t *from,
                        size_t size) __CPP2RUST_NOTHROW {
  return wcsncpy(to, from, size) + wcsnlen(from, size);
}

inline int wcsncasecmp(const wchar_t *a, const wchar_t *b,
                       size_t size) __CPP2RUST_NOTHROW {
  for (size_t i = 0; i < size; ++i) {
    int x = (int)towlower((wint_t)a[i]);
    int y = (int)towlower((wint_t)b[i]);
    if (x != y) {
      return x < y ? -1 : 1;
    }
    if (x == 0) {
      break;
    }
  }
  return 0;
}

inline int wcscasecmp(const wchar_t *a, const wchar_t *b) __CPP2RUST_NOTHROW {
  return wcsncasecmp(a, b, (size_t)-1);
}
#endif

inline wchar_t *wcsncat(wchar_t *to, const wchar_t *from,
                        size_t size) __CPP2RUST_NOTHROW {
  wchar_t *end = to + wcslen(to);
  while (size > 0 && *from != L'\0') {
    *end = *from;
    ++end;
    ++from;
    --size;
  }
  *end = L'\0';
  return to;
}

#ifdef __USE_XOPEN
inline int wcwidth(wchar_t c) __CPP2RUST_NOTHROW {
  return __cpp2rust_wcwidth(c);
}

inline int wcswidth(const wchar_t *string, size_t size) __CPP2RUST_NOTHROW {
  int width = 0;
  for (size_t i = 0; i < size && string[i] != L'\0'; ++i) {
    int columns = wcwidth(string[i]);
    if (columns < 0) {
      return -1;
    }
    width += columns;
  }
  return width;
}
#endif

#ifdef __USE_GNU
inline wchar_t *wmempcpy(wchar_t *to, const wchar_t *from,
                         size_t size) __CPP2RUST_NOTHROW {
  return wmemcpy(to, from, size) + size;
}

inline wint_t getwc_unlocked(FILE *stream) { return fgetwc(stream); }

inline wint_t getwchar_unlocked(void) { return fgetwc(stdin); }

inline wint_t fgetwc_unlocked(FILE *stream) { return fgetwc(stream); }

inline wchar_t *fgetws_unlocked(wchar_t *to, int size, FILE *stream) {
  return fgetws(to, size, stream);
}

inline wint_t putwc_unlocked(wchar_t c, FILE *stream) {
  return fputwc(c, stream);
}

inline wint_t putwchar_unlocked(wchar_t c) { return fputwc(c, stdout); }

inline wint_t fputwc_unlocked(wchar_t c, FILE *stream) {
  return fputwc(c, stream);
}

inline int fputws_unlocked(const wchar_t *from, FILE *stream) {
  return fputws(from, stream);
}
#endif

#undef __CPP2RUST_NOTHROW
#ifdef __cplusplus
}
#endif
#pragma GCC diagnostic pop
#endif
