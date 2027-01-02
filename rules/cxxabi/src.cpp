// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cxxabi.h>

char *f1(const char *a0) { return __cxxabiv1::__cpp2rust_demangle(a0); }

char *f2() { return __cxxabiv1::__cpp2rust_exception_type(); }
