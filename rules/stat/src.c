// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <sys/stat.h>
#include <sys/statvfs.h>

typedef struct stat t1;
typedef struct statvfs t2;

int f1(const char *pathname, struct stat *statbuf) {
  return stat(pathname, statbuf);
}

int f2(int fd, struct stat *statbuf) { return fstat(fd, statbuf); }

int f3(const char *pathname, mode_t mode) { return mkdir(pathname, mode); }

#if defined(__APPLE__)
struct timespec f4(struct stat a0) { return a0.st_atimespec; }
struct timespec f5(struct stat a0) { return a0.st_mtimespec; }
struct timespec f6(struct stat a0) { return a0.st_ctimespec; }
#else
struct timespec f4(struct stat a0) { return a0.st_atim; }
struct timespec f5(struct stat a0) { return a0.st_mtim; }
struct timespec f6(struct stat a0) { return a0.st_ctim; }
#endif

int f7(const char *path, struct stat *buf) { return lstat(path, buf); }

int f8(const char *path, mode_t mode) { return chmod(path, mode); }

int f9(int fd, mode_t mode) { return fchmod(fd, mode); }

int f10(int dirfd, const char *path, const struct timespec times[2],
        int flags) {
  return utimensat(dirfd, path, times, flags);
}

int f11(const char *path, mode_t mode) { return mkfifo(path, mode); }

mode_t f12(mode_t mask) { return umask(mask); }

int f13(const char *path, struct statvfs *buf) { return statvfs(path, buf); }

int f14(int fd, struct statvfs *buf) { return fstatvfs(fd, buf); }

time_t f15(struct stat a0) { return a0.st_atime; }
time_t f16(struct stat a0) { return a0.st_mtime; }
time_t f17(struct stat a0) { return a0.st_ctime; }

int f18(int a0, const char *a1, struct stat *a2, int a3) {
  return fstatat(a0, a1, a2, a3);
}
