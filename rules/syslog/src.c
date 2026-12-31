// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <stdarg.h>
#include <syslog.h>

void (*f1)(int, const char *, ...) = syslog;

void f2(int a0, const char *a1, va_list a2) { return (vsyslog)(a0, a1, a2); }

void f3(const char *a0, int a1, int a2) { return openlog(a0, a1, a2); }
