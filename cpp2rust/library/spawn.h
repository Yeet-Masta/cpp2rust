// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of glibc in terms of fork and exec, without a namespace.
#ifndef CPP2RUST_LIBRARY_SPAWN_H
#define CPP2RUST_LIBRARY_SPAWN_H

#include <errno.h>
#include <fcntl.h>
#include <features.h>
#include <sched.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
extern char **environ;
int chdir(const char *);
int fchdir(int);
int execve(const char *, char *const[], char *const[]);
int execvpe(const char *, char *const[], char *const[]);
int pipe2(int[2], int);
int seteuid(__uid_t);
int setegid(__gid_t);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 37 "spawn.h"
#define POSIX_SPAWN_RESETIDS 0x01
#define POSIX_SPAWN_SETPGROUP 0x02
#define POSIX_SPAWN_SETSIGDEF 0x04
#define POSIX_SPAWN_SETSIGMASK 0x08
#define POSIX_SPAWN_SETSCHEDPARAM 0x10
#define POSIX_SPAWN_SETSCHEDULER 0x20
#ifdef __USE_GNU
#define POSIX_SPAWN_USEVFORK 0x40
#define POSIX_SPAWN_SETSID 0x80
#endif

typedef struct {
  short __flags;
  __pid_t __pgrp;
  sigset_t __sd;
  sigset_t __ss;
  struct sched_param __sp;
  int __policy;
} posix_spawnattr_t;

struct __spawn_action {
  // The function, as the first letter of its name.
  char __kind;
  int __fd;
  int __new_fd;
  char *__path;
  int __flags;
  __mode_t __mode;
};

typedef struct {
  int __allocated;
  int __used;
  struct __spawn_action *__actions;
} posix_spawn_file_actions_t;

#ifdef __cplusplus
extern "C" {
#endif
inline int posix_spawnattr_init(posix_spawnattr_t *attr) {
  attr->__flags = 0;
  attr->__pgrp = 0;
  sigemptyset(&attr->__sd);
  sigemptyset(&attr->__ss);
  attr->__sp.sched_priority = 0;
  attr->__policy = 0;
  return 0;
}

inline int posix_spawnattr_destroy(posix_spawnattr_t *attr) {
  (void)attr;
  return 0;
}

inline int posix_spawnattr_getsigdefault(const posix_spawnattr_t *attr,
                                         sigset_t *set) {
  *set = attr->__sd;
  return 0;
}

inline int posix_spawnattr_setsigdefault(posix_spawnattr_t *attr,
                                         const sigset_t *set) {
  attr->__sd = *set;
  return 0;
}

inline int posix_spawnattr_getsigmask(const posix_spawnattr_t *attr,
                                      sigset_t *set) {
  *set = attr->__ss;
  return 0;
}

inline int posix_spawnattr_setsigmask(posix_spawnattr_t *attr,
                                      const sigset_t *set) {
  attr->__ss = *set;
  return 0;
}

inline int posix_spawnattr_getflags(const posix_spawnattr_t *attr,
                                    short *flags) {
  *flags = attr->__flags;
  return 0;
}

inline int posix_spawnattr_setflags(posix_spawnattr_t *attr, short flags) {
  if (flags & ~0xff) {
    return EINVAL;
  }
  attr->__flags = flags;
  return 0;
}

inline int posix_spawnattr_getpgroup(const posix_spawnattr_t *attr,
                                     __pid_t *group) {
  *group = attr->__pgrp;
  return 0;
}

inline int posix_spawnattr_setpgroup(posix_spawnattr_t *attr, __pid_t group) {
  attr->__pgrp = group;
  return 0;
}

inline int posix_spawnattr_getschedpolicy(const posix_spawnattr_t *attr,
                                          int *policy) {
  *policy = attr->__policy;
  return 0;
}

inline int posix_spawnattr_setschedpolicy(posix_spawnattr_t *attr, int policy) {
  attr->__policy = policy;
  return 0;
}

inline int posix_spawnattr_getschedparam(const posix_spawnattr_t *attr,
                                         struct sched_param *param) {
  *param = attr->__sp;
  return 0;
}

inline int posix_spawnattr_setschedparam(posix_spawnattr_t *attr,
                                         const struct sched_param *param) {
  attr->__sp = *param;
  return 0;
}

inline int posix_spawn_file_actions_init(posix_spawn_file_actions_t *actions) {
  actions->__allocated = 0;
  actions->__used = 0;
  actions->__actions = 0;
  return 0;
}

inline int
posix_spawn_file_actions_destroy(posix_spawn_file_actions_t *actions) {
  for (int i = 0; i < actions->__used; ++i) {
    free(actions->__actions[i].__path);
  }
  free(actions->__actions);
  return 0;
}

inline int __cpp2rust_add_action(posix_spawn_file_actions_t *actions, char kind,
                                 int fd, int new_fd, const char *path,
                                 int flags, __mode_t mode) {
  if (fd < 0 || new_fd < 0) {
    return EBADF;
  }
  if (actions->__used == actions->__allocated) {
    int count = actions->__allocated + 8;
    struct __spawn_action *larger =
        (struct __spawn_action *)calloc(count, sizeof(struct __spawn_action));
    if (!larger) {
      return ENOMEM;
    }
    for (int i = 0; i < actions->__used; ++i) {
      larger[i] = actions->__actions[i];
    }
    free(actions->__actions);
    actions->__actions = larger;
    actions->__allocated = count;
  }
  char *copy = 0;
  if (path) {
    copy = strdup(path);
    if (!copy) {
      return ENOMEM;
    }
  }
  struct __spawn_action *action = &actions->__actions[actions->__used++];
  action->__kind = kind;
  action->__fd = fd;
  action->__new_fd = new_fd;
  action->__path = copy;
  action->__flags = flags;
  action->__mode = mode;
  return 0;
}

inline int posix_spawn_file_actions_addopen(posix_spawn_file_actions_t *actions,
                                            int fd, const char *path, int flags,
                                            __mode_t mode) {
  return __cpp2rust_add_action(actions, 'o', fd, 0, path, flags, mode);
}

inline int
posix_spawn_file_actions_addclose(posix_spawn_file_actions_t *actions, int fd) {
  return __cpp2rust_add_action(actions, 'c', fd, 0, 0, 0, 0);
}

inline int posix_spawn_file_actions_adddup2(posix_spawn_file_actions_t *actions,
                                            int fd, int new_fd) {
  return __cpp2rust_add_action(actions, 'd', fd, new_fd, 0, 0, 0);
}

#ifdef __USE_MISC
inline int
posix_spawn_file_actions_addchdir_np(posix_spawn_file_actions_t *actions,
                                     const char *path) {
  return __cpp2rust_add_action(actions, 'C', 0, 0, path, 0, 0);
}

inline int
posix_spawn_file_actions_addfchdir_np(posix_spawn_file_actions_t *actions,
                                      int fd) {
  return __cpp2rust_add_action(actions, 'f', fd, 0, 0, 0, 0);
}

inline int
posix_spawn_file_actions_addclosefrom_np(posix_spawn_file_actions_t *actions,
                                         int from) {
  return __cpp2rust_add_action(actions, 'F', from, 0, 0, 0, 0);
}
#endif

// Returns whether it is done. Moves the pipe if the action needs its number.
inline int __cpp2rust_do_action(const struct __spawn_action *action,
                                int *status_fd) {
  int used = action->__kind == 'd' ? action->__new_fd : action->__fd;
  if (used == *status_fd && action->__kind != 'f' && action->__kind != 'C') {
    int moved = fcntl(*status_fd, F_DUPFD_CLOEXEC, used + 1);
    if (moved < 0) {
      return 0;
    }
    close(*status_fd);
    *status_fd = moved;
  }
  switch (action->__kind) {
  case 'o': {
    close(action->__fd);
    int fd = open(action->__path, action->__flags, action->__mode);
    if (fd < 0) {
      return 0;
    }
    if (fd != action->__fd) {
      if (dup2(fd, action->__fd) < 0) {
        return 0;
      }
      close(fd);
    }
    return 1;
  }
  case 'c':
    close(action->__fd);
    return 1;
  case 'd':
    if (action->__fd == action->__new_fd) {
      // The descriptor is kept by exec.
      int flags = fcntl(action->__fd, F_GETFD);
      return flags >= 0 &&
             fcntl(action->__fd, F_SETFD, flags & ~FD_CLOEXEC) == 0;
    }
    return dup2(action->__fd, action->__new_fd) >= 0;
  case 'C':
    return chdir(action->__path) == 0;
  case 'f':
    return fchdir(action->__fd) == 0;
  default: {
    long limit = sysconf(_SC_OPEN_MAX);
    if (limit < 0 || limit > 65536) {
      limit = 65536;
    }
    for (int fd = action->__fd; fd < limit; ++fd) {
      if (fd != *status_fd) {
        close(fd);
      }
    }
    return 1;
  }
  }
}

// The child, which writes the error to the pipe if there is one.
inline void __cpp2rust_spawn_child(int status_fd, const char *file,
                                   const posix_spawn_file_actions_t *actions,
                                   const posix_spawnattr_t *attr,
                                   char *const argv[], char *const env[],
                                   int search) {
  int flags = attr ? attr->__flags : 0;
  int is_ready = 1;
  sigset_t mask;
  sigprocmask(SIG_BLOCK, 0, &mask);
  for (int sig = 1; sig < 65; ++sig) {
    if (sig == SIGKILL || sig == SIGSTOP || sig == 32 || sig == 33) {
      continue;
    }
    struct sigaction action;
    if ((flags & POSIX_SPAWN_SETSIGDEF) && sigismember(&attr->__sd, sig)) {
      signal(sig, SIG_DFL);
    } else if (sigaction(sig, 0, &action) == 0 &&
               action.sa_handler != SIG_IGN) {
      signal(sig, SIG_DFL);
    }
  }
  if (flags & POSIX_SPAWN_SETSCHEDULER) {
    is_ready = sched_setscheduler(0, attr->__policy, &attr->__sp) >= 0;
  } else if (flags & POSIX_SPAWN_SETSCHEDPARAM) {
    is_ready = sched_setparam(0, &attr->__sp) == 0;
  }
  if (is_ready && (flags & 0x80)) {
    is_ready = setsid() >= 0;
  }
  if (is_ready && (flags & POSIX_SPAWN_SETPGROUP)) {
    is_ready = setpgid(0, attr->__pgrp) == 0;
  }
  if (is_ready && (flags & POSIX_SPAWN_RESETIDS)) {
    is_ready = seteuid(getuid()) == 0 && setegid(getgid()) == 0;
  }
  for (int i = 0; is_ready && actions && i < actions->__used; ++i) {
    is_ready = __cpp2rust_do_action(&actions->__actions[i], &status_fd);
  }
  if (is_ready) {
    if (flags & POSIX_SPAWN_SETSIGMASK) {
      mask = attr->__ss;
    }
    sigprocmask(SIG_SETMASK, &mask, 0);
    if (search) {
      execvpe(file, argv, env ? env : environ);
    } else {
      execve(file, argv, env ? env : environ);
    }
  }
  int error = errno;
  if (write(status_fd, &error, sizeof error) < 0) {
    _exit(126);
  }
  _exit(127);
}

inline int __cpp2rust_spawn(__pid_t *pid, const char *file,
                            const posix_spawn_file_actions_t *actions,
                            const posix_spawnattr_t *attr, char *const argv[],
                            char *const env[], int search) {
  int saved = errno;
  int status[2];
  if (pipe2(status, O_CLOEXEC) != 0) {
    int error = errno;
    errno = saved;
    return error;
  }
  __pid_t child = fork();
  int error = 0;
  if (child == 0) {
    close(status[0]);
    __cpp2rust_spawn_child(status[1], file, actions, attr, argv, env, search);
  } else if (child < 0) {
    error = errno;
  }
  close(status[1]);
  if (child > 0) {
    ssize_t size;
    do {
      size = read(status[0], &error, sizeof error);
    } while (size < 0 && errno == EINTR);
    if (size == (ssize_t)sizeof error) {
      while (waitpid(child, 0, 0) < 0 && errno == EINTR) {
      }
    } else {
      error = 0;
      if (pid) {
        *pid = child;
      }
    }
  }
  close(status[0]);
  errno = saved;
  return error;
}

inline int posix_spawn(__pid_t *pid, const char *path,
                       const posix_spawn_file_actions_t *actions,
                       const posix_spawnattr_t *attr, char *const argv[],
                       char *const env[]) {
  return __cpp2rust_spawn(pid, path, actions, attr, argv, env, 0);
}

inline int posix_spawnp(__pid_t *pid, const char *file,
                        const posix_spawn_file_actions_t *actions,
                        const posix_spawnattr_t *attr, char *const argv[],
                        char *const env[]) {
  return __cpp2rust_spawn(pid, file, actions, attr, argv, env, 1);
}
#ifdef __cplusplus
}
#endif
#endif
