// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <err.h>
#include <stdarg.h>

void (*f1)(const char *, ...) = warn;

void (*f2)(const char *, ...) = warnx;

void (*f3)(int, const char *, ...) = err;

void (*f4)(int, const char *, ...) = errx;

void f5(const char *a0, va_list a1) { return (vwarn)(a0, a1); }

void f6(const char *a0, va_list a1) { return (vwarnx)(a0, a1); }

void f7(int a0, const char *a1, va_list a2) { return (verr)(a0, a1, a2); }

void f8(int a0, const char *a1, va_list a2) { return (verrx)(a0, a1, a2); }
