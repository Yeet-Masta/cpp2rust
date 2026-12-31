// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take a struct msghdr, whose translation the runtime
// doesn't know. Without a namespace.
#ifndef CPP2RUST_LIBRARY_SYS_SOCKET_H
#define CPP2RUST_LIBRARY_SYS_SOCKET_H

#define sendmsg(fd, message, flags) __system_sendmsg(fd, message, flags)
#define recvmsg(fd, message, flags) __system_recvmsg(fd, message, flags)
#define sendmmsg(fd, messages, count, flags)                                   \
  __system_sendmmsg(fd, messages, count, flags)
#define recvmmsg(fd, messages, count, flags, time)                             \
  __system_recvmmsg(fd, messages, count, flags, time)
#define __cmsg_nxthdr(message, cmsg) __system_cmsg_nxthdr(message, cmsg)
#include_next <sys/socket.h>
#undef sendmsg
#undef recvmsg
#undef sendmmsg
#undef recvmmsg
#undef __cmsg_nxthdr
#undef CMSG_DATA
#define CMSG_DATA(cmsg) ((unsigned char *)((struct cmsghdr *)(cmsg) + 1))

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
ssize_t __cpp2rust_sendmsg(int fd, void *name, socklen_t name_size,
                           const struct iovec *parts, size_t count,
                           void *control, size_t control_size, int flags);
// Changes the sizes. The flags are those of the message afterwards.
ssize_t __cpp2rust_recvmsg(int fd, void *name, socklen_t *name_size,
                           const struct iovec *parts, size_t count,
                           void *control, size_t *control_size, int *flags);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 42 "sys/socket.h"
static inline struct cmsghdr *__cmsg_nxthdr(struct msghdr *message,
                                            struct cmsghdr *cmsg) {
  if (cmsg->cmsg_len < sizeof(struct cmsghdr)) {
    return 0;
  }
  unsigned char *end =
      (unsigned char *)message->msg_control + message->msg_controllen;
  size_t rest = end - (unsigned char *)cmsg;
  size_t size = CMSG_ALIGN(cmsg->cmsg_len);
  if (rest < size + sizeof(struct cmsghdr)) {
    return 0;
  }
  return (struct cmsghdr *)((unsigned char *)cmsg + size);
}

static inline ssize_t sendmsg(int fd, const struct msghdr *message, int flags) {
  return __cpp2rust_sendmsg(fd, message->msg_name, message->msg_namelen,
                            message->msg_iov, message->msg_iovlen,
                            message->msg_control, message->msg_controllen,
                            flags);
}

static inline ssize_t recvmsg(int fd, struct msghdr *message, int flags) {
  socklen_t name_size = message->msg_namelen;
  size_t control_size = message->msg_controllen;
  ssize_t result = __cpp2rust_recvmsg(
      fd, message->msg_name, &name_size, message->msg_iov, message->msg_iovlen,
      message->msg_control, &control_size, &flags);
  if (result >= 0) {
    message->msg_namelen = name_size;
    message->msg_controllen = control_size;
    message->msg_flags = flags;
  }
  return result;
}

#ifdef __USE_GNU
static inline int sendmmsg(int fd, struct mmsghdr *messages, unsigned count,
                           int flags) {
  for (unsigned i = 0; i < count; ++i) {
    ssize_t size = sendmsg(fd, &messages[i].msg_hdr, flags);
    if (size < 0) {
      return i ? (int)i : -1;
    }
    messages[i].msg_len = (unsigned)size;
  }
  return (int)count;
}

// The time is only looked at after a message, like in the kernel, where it
// isn't of use.
static inline int recvmmsg(int fd, struct mmsghdr *messages, unsigned count,
                           int flags, struct timespec *time) {
  (void)time;
  int first = flags & ~MSG_WAITFORONE;
  for (unsigned i = 0; i < count; ++i) {
    ssize_t size = recvmsg(fd, &messages[i].msg_hdr,
                           i && first != flags ? first | MSG_DONTWAIT : first);
    if (size < 0) {
      return i ? (int)i : -1;
    }
    messages[i].msg_len = (unsigned)size;
  }
  return (int)count;
}
#endif
#endif
