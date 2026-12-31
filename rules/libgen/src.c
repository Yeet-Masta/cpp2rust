// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <libgen.h>

char *f1(char *a0) { return basename(a0); }

char *f2(char *a0) { return dirname(a0); }
