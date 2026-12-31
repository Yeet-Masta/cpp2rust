// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <sys/mman.h>

void *f1(void *a0, size_t a1, int a2, int a3, int a4, off_t a5) {
  return mmap(a0, a1, a2, a3, a4, a5);
}

int f2(void *a0, size_t a1) { return munmap(a0, a1); }

int f3(void *a0, size_t a1, int a2) { return msync(a0, a1, a2); }

int f4(void *a0, size_t a1, int a2) { return mprotect(a0, a1, a2); }

int f5(void *a0, size_t a1, int a2) { return madvise(a0, a1, a2); }

int f6(const void *a0, size_t a1) { return mlock(a0, a1); }

int f7(const void *a0, size_t a1) { return munlock(a0, a1); }

#ifdef __linux__
void *(*f8)(void *, size_t, size_t, int, ...) = mremap;

int f9(void *a0, size_t a1, unsigned char *a2) { return mincore(a0, a1, a2); }

int f10(const void *a0, size_t a1, unsigned a2) { return mlock2(a0, a1, a2); }
#endif

int f11(void *a0, size_t a1, int a2) { return posix_madvise(a0, a1, a2); }
