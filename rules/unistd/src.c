// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <stdio.h>
#include <unistd.h>

int f1(int fd) { return close(fd); }

off_t f2(int fd, off_t offset, int whence) { return lseek(fd, offset, whence); }

ssize_t f3(int fd, void *buf, size_t count) { return read(fd, buf, count); }

int f4(const char *pathname) { return unlink(pathname); }

int f5(int pipefd[2]) { return pipe(pipefd); }

int f6(int fd, off_t length) { return ftruncate(fd, length); }

int f7(int fd) { return isatty(fd); }

uid_t f8(void) { return geteuid(); }

int f9(char *name, size_t len) { return gethostname(name, len); }

ssize_t f10(int fd, const void *buf, size_t count) {
  return write(fd, buf, count);
}

int f11(const char *pathname) { return rmdir(pathname); }

void f12(int a0) { return _exit(a0); }

long f13(int a0) { return sysconf(a0); }

int f14(const char *from, const char *to) { return link(from, to); }

int f15(const char *target, const char *path) { return symlink(target, path); }

ssize_t f16(const char *path, char *buf, size_t size) {
  return readlink(path, buf, size);
}

int f17(const char *path, off_t length) { return truncate(path, length); }

char *f18(char *buf, size_t size) { return getcwd(buf, size); }

int f19(const char *path) { return chdir(path); }

int f20(const char *path, int mode) { return access(path, mode); }

pid_t f21(void) { return getpid(); }

pid_t f22(void) { return getppid(); }

uid_t f23(void) { return getuid(); }

gid_t f24(void) { return getgid(); }

gid_t f25(void) { return getegid(); }

int f26(int fd) { return dup(fd); }

int f27(int fd) { return fsync(fd); }

unsigned f28(unsigned seconds) { return sleep(seconds); }

int f29(useconds_t time) { return usleep(time); }

unsigned f30(unsigned seconds) { return alarm(seconds); }

int f31(void) { return pause(); }

int f32(int a0, int a1) { return dup2(a0, a1); }

int f33(int a0, gid_t *a1) { return getgroups(a0, a1); }

char *f34(void) { return getlogin(); }

char *f35(char *a0) { return ctermid(a0); }

char *f36(int a0) { return ttyname(a0); }

size_t f37(int a0, char *a1, size_t a2) { return confstr(a0, a1, a2); }

int f38(void *a0, size_t a1) { return getentropy(a0, a1); }

#ifdef __linux__
#include <sys/random.h>

char *f39(void) { return get_current_dir_name(); }

ssize_t f40(void *a0, size_t a1, unsigned a2) { return getrandom(a0, a1, a2); }
#endif

char ***f41(void) { return cpp2rust_environ(); }
