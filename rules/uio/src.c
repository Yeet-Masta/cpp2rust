// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <sys/uio.h>
#include <unistd.h>

typedef struct iovec t1;

ssize_t f1(int a0, const struct iovec *a1, int a2) { return readv(a0, a1, a2); }

ssize_t f2(int a0, const struct iovec *a1, int a2) {
  return writev(a0, a1, a2);
}

ssize_t f3(int a0, void *a1, size_t a2, off_t a3) {
  return pread(a0, a1, a2, a3);
}

ssize_t f4(int a0, const void *a1, size_t a2, off_t a3) {
  return pwrite(a0, a1, a2, a3);
}

ssize_t f5(int a0, const struct iovec *a1, int a2, off_t a3) {
  return preadv(a0, a1, a2, a3);
}

ssize_t f6(int a0, const struct iovec *a1, int a2, off_t a3) {
  return pwritev(a0, a1, a2, a3);
}

#include <sys/socket.h>

ssize_t f7(int a0, void *a1, socklen_t a2, const struct iovec *a3, size_t a4,
           void *a5, size_t a6, int a7) {
  return __cpp2rust_sendmsg(a0, a1, a2, a3, a4, a5, a6, a7);
}

ssize_t f8(int a0, void *a1, socklen_t *a2, const struct iovec *a3, size_t a4,
           void *a5, size_t *a6, int *a7) {
  return __cpp2rust_recvmsg(a0, a1, a2, a3, a4, a5, a6, a7);
}

#ifdef __linux__
#include <fcntl.h>

ssize_t f9(int a0, const struct iovec *a1, size_t a2, unsigned a3) {
  return vmsplice(a0, a1, a2, a3);
}
#endif

#ifdef __linux__
ssize_t f10(int a0, const struct iovec *a1, int a2, off_t a3, int a4) {
  return preadv2(a0, a1, a2, a3, a4);
}

ssize_t f11(int a0, const struct iovec *a1, int a2, off_t a3, int a4) {
  return pwritev2(a0, a1, a2, a3, a4);
}
#endif
