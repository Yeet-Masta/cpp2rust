// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <fenv.h>

int f1(int a0) { return feclearexcept(a0); }

int f2(int a0) { return feraiseexcept(a0); }

int f3(int a0) { return fetestexcept(a0); }

int f4(void) { return fegetround(); }

int f5(int a0) { return fesetround(a0); }
