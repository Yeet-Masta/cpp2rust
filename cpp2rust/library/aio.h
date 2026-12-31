// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The operations are done when they are requested, which POSIX allows. Without
// a namespace.
#ifndef CPP2RUST_LIBRARY_AIO_H
#define CPP2RUST_LIBRARY_AIO_H

#include <bits/cpp2rust_notify.h>
#include <errno.h>
#include <fcntl.h>
#include <features.h>
#include <sys/types.h>
#include <unistd.h>

// Not a system header, even if one includes it.
# 18 "aio.h"
struct aiocb {
  int aio_fildes;
  int aio_lio_opcode;
  int aio_reqprio;
  volatile void *aio_buf;
  size_t aio_nbytes;
  struct sigevent aio_sigevent;
  int __error_code;
  ssize_t __return_value;
  __off64_t aio_offset;
};

#ifdef __USE_GNU
struct aioinit {
  int aio_threads;
  int aio_num;
  int aio_locks;
  int aio_usedba;
  int aio_debug;
  int aio_numusers;
  int aio_idle_time;
  int aio_reserved;
};
#endif

enum { AIO_CANCELED, AIO_NOTCANCELED, AIO_ALLDONE };
#define AIO_CANCELED AIO_CANCELED
#define AIO_NOTCANCELED AIO_NOTCANCELED
#define AIO_ALLDONE AIO_ALLDONE
enum { LIO_READ, LIO_WRITE, LIO_NOP };
#define LIO_READ LIO_READ
#define LIO_WRITE LIO_WRITE
#define LIO_NOP LIO_NOP
enum { LIO_WAIT, LIO_NOWAIT };
#define LIO_WAIT LIO_WAIT
#define LIO_NOWAIT LIO_NOWAIT

static inline int __cpp2rust_aio_end(struct aiocb *cb, ssize_t result) {
  cb->__return_value = result;
  cb->__error_code = result < 0 ? errno : 0;
  __cpp2rust_notify(&cb->aio_sigevent);
  return 0;
}

static inline int aio_read(struct aiocb *cb) {
  ssize_t n = pread(cb->aio_fildes, (void *)cb->aio_buf, cb->aio_nbytes,
                    cb->aio_offset);
  if (n < 0 && errno == ESPIPE) {
    n = read(cb->aio_fildes, (void *)cb->aio_buf, cb->aio_nbytes);
  }
  return __cpp2rust_aio_end(cb, n);
}

static inline int aio_write(struct aiocb *cb) {
  ssize_t n = pwrite(cb->aio_fildes, (const void *)cb->aio_buf, cb->aio_nbytes,
                     cb->aio_offset);
  if (n < 0 && errno == ESPIPE) {
    n = write(cb->aio_fildes, (const void *)cb->aio_buf, cb->aio_nbytes);
  }
  return __cpp2rust_aio_end(cb, n);
}

static inline int aio_fsync(int operation, struct aiocb *cb) {
  if (operation != O_SYNC && operation != O_DSYNC) {
    errno = EINVAL;
    return -1;
  }
  return __cpp2rust_aio_end(cb, fsync(cb->aio_fildes));
}

static inline int aio_error(const struct aiocb *cb) { return cb->__error_code; }

static inline ssize_t aio_return(struct aiocb *cb) {
  return cb->__return_value;
}

static inline int aio_cancel(int fd, struct aiocb *cb) {
  (void)cb;
  return fcntl(fd, F_GETFD) < 0 ? -1 : AIO_ALLDONE;
}

static inline int aio_suspend(const struct aiocb *const list[], int count,
                              const struct timespec *time) {
  (void)list;
  (void)count;
  (void)time;
  return 0;
}

static inline int lio_listio(int mode, struct aiocb *const list[], int count,
                             struct sigevent *event) {
  if (mode != LIO_WAIT && mode != LIO_NOWAIT) {
    errno = EINVAL;
    return -1;
  }
  int failed = 0;
  for (int i = 0; i < count; ++i) {
    struct aiocb *cb = list[i];
    if (!cb || cb->aio_lio_opcode == LIO_NOP) {
      continue;
    }
    if (cb->aio_lio_opcode == LIO_READ) {
      aio_read(cb);
    } else {
      aio_write(cb);
    }
    failed |= cb->__error_code;
  }
  if (mode == LIO_NOWAIT) {
    if (event) {
      __cpp2rust_notify(event);
    }
  } else if (failed) {
    errno = EIO;
    return -1;
  }
  return 0;
}

#ifdef __USE_GNU
static inline void aio_init(const struct aioinit *init) { (void)init; }
#endif

#ifdef __USE_LARGEFILE64
#define aiocb64 aiocb
#define aio_read64 aio_read
#define aio_write64 aio_write
#define aio_fsync64 aio_fsync
#define aio_error64 aio_error
#define aio_return64 aio_return
#define aio_cancel64 aio_cancel
#define aio_suspend64 aio_suspend
#define lio_listio64 lio_listio
#endif
#endif
