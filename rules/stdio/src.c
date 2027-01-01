// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <stdarg.h>
#include <stdio.h>

typedef FILE *t1;
typedef FILE t2;

FILE *f1(const char *pathname, const char *mode) {
  return fopen(pathname, mode);
}

int f2(FILE *stream) { return fclose(stream); }

long f3(FILE *stream) { return ftell(stream); }

int f4(FILE *stream, long offset, int whence) {
  return fseek(stream, offset, whence);
}

size_t f5(void *ptr, size_t size, size_t nmemb, FILE *stream) {
  return fread(ptr, size, nmemb, stream);
}

size_t f6(const void *ptr, size_t size, size_t nmemb, FILE *stream) {
  return fwrite(ptr, size, nmemb, stream);
}

int f7(FILE *stream) { return fflush(stream); }

FILE *f8(void) { return stdout; }

FILE *f9(void) { return stderr; }

FILE *f10(void) { return stdin; }

int f11(int c, FILE *stream) { return fputc(c, stream); }

int f12(const char *s, FILE *stream) { return fputs(s, stream); }

int f13(const char *s) { return puts(s); }

int f14(FILE *stream) { return fileno(stream); }

int f15(FILE *stream) { return ferror(stream); }

int f16(FILE *stream) { return feof(stream); }

char *f17(char *s, int n, FILE *stream) { return fgets(s, n, stream); }

FILE *f18(const char *pathname, const char *mode, FILE *stream) {
  return freopen(pathname, mode, stream);
}

int f19(FILE *stream, off_t offset, int whence) {
  return fseeko(stream, offset, whence);
}

FILE *f20(int fd, const char *mode) { return fdopen(fd, mode); }

int (*f21)(char *, size_t, const char *, ...) = snprintf;

int f22(const char *a0, const char *a1) { return rename(a0, a1); }

int f23(FILE *stream) { return getc(stream); }

int f24(FILE *stream, char *buf, int mode, size_t size) {
  return setvbuf(stream, buf, mode, size);
}

int f25(void) { return SEEK_SET; }

int f26(void) { return SEEK_CUR; }

int f27(void) { return SEEK_END; }

int (*f28)(FILE *, const char *, ...) = fprintf;

int (*f29)(const char *, ...) = printf;

int f30(const char *a0) { return remove(a0); }

int f31(FILE *a0) { return fgetc(a0); }

int f32(void) { return getchar(); }

int f33(int a0, FILE *a1) { return ungetc(a0, a1); }

int f34(int a0, FILE *a1) { return putc(a0, a1); }

int f35(int a0) { return putchar(a0); }

void f36(FILE *a0) { return rewind(a0); }

void f37(FILE *a0) { return clearerr(a0); }

int f38(FILE *a0, fpos_t *a1) { return fgetpos(a0, a1); }

int f39(FILE *a0, const fpos_t *a1) { return fsetpos(a0, a1); }

FILE *f40(void) { return tmpfile(); }

void f41(FILE *a0, char *a1) { return setbuf(a0, a1); }

void f42(const char *a0) { return perror(a0); }

ssize_t f43(char **a0, size_t *a1, FILE *a2) { return getline(a0, a1, a2); }

ssize_t f44(char **a0, size_t *a1, int a2, FILE *a3) {
  return getdelim(a0, a1, a2, a3);
}

long f45(FILE *a0) { return ftello(a0); }

FILE *f46(const char *a0, const char *a1) { return popen(a0, a1); }

int f47(FILE *a0) { return pclose(a0); }

int f48(const char *a0, FILE *a1) { return fputs_unlocked(a0, a1); }

int (*f49)(int, const char *, ...) = dprintf;

int (*f50)(const char *, ...) = scanf;

int (*f51)(FILE *, const char *, ...) = fscanf;

int (*f52)(const char *, const char *, ...) = sscanf;

int f53(const char *a0, va_list a1) { return (vprintf)(a0, a1); }

int f54(FILE *a0, const char *a1, va_list a2) { return (vfprintf)(a0, a1, a2); }

int f55(char *a0, const char *a1, va_list a2) { return (vsprintf)(a0, a1, a2); }

int f56(char *a0, size_t a1, const char *a2, va_list a3) {
  return (vsnprintf)(a0, a1, a2, a3);
}

int f57(int a0, const char *a1, va_list a2) { return (vdprintf)(a0, a1, a2); }

int f58(char **a0, const char *a1, va_list a2) {
  return (vasprintf)(a0, a1, a2);
}

int (*f59)(char **, const char *, ...) = asprintf;

int f60(const char *a0, va_list a1) { return (vscanf)(a0, a1); }

int f61(FILE *a0, const char *a1, va_list a2) { return (vfscanf)(a0, a1, a2); }

int f62(const char *a0, const char *a1, va_list a2) {
  return (vsscanf)(a0, a1, a2);
}

typedef fpos_t t3;

#ifdef __linux__
typedef fpos64_t t5;

int f81(FILE *a0, fpos64_t *a1) { return fgetpos64(a0, a1); }

int f82(FILE *a0, const fpos64_t *a1) { return fsetpos64(a0, a1); }
#endif

#if defined(__GLIBC__)
typedef struct _IO_FILE t4;
#endif

int (*f63)(char *, const char *, ...) = sprintf;

FILE *f64(void *a0, size_t a1, const char *a2) { return fmemopen(a0, a1, a2); }

FILE *f65(char **a0, size_t *a1) { return open_memstream(a0, a1); }

int f66(FILE *a0) { return (getc_unlocked)(a0); }

int f67(FILE *a0) { return fgetc_unlocked(a0); }

int f68(void) { return (getchar_unlocked)(); }

int f69(int a0, FILE *a1) { return (putc_unlocked)(a0, a1); }

int f70(int a0, FILE *a1) { return fputc_unlocked(a0, a1); }

int f71(int a0) { return (putchar_unlocked)(a0); }

size_t f72(void *a0, size_t a1, size_t a2, FILE *a3) {
  return fread_unlocked(a0, a1, a2, a3);
}

size_t f73(const void *a0, size_t a1, size_t a2, FILE *a3) {
  return fwrite_unlocked(a0, a1, a2, a3);
}

void f74(FILE *a0) { return flockfile(a0); }

void f75(FILE *a0) { return funlockfile(a0); }

int f76(FILE *a0) { return ftrylockfile(a0); }

void f77(FILE *a0, char *a1, size_t a2) { return setbuffer(a0, a1, a2); }

void f78(FILE *a0) { return setlinebuf(a0); }

int f79(FILE *a0) { return getw(a0); }

int f80(int a0, FILE *a1) { return putw(a0, a1); }

#ifdef __linux__
FILE *f83(void *a0, const char *a1, ssize_t (*a2)(void *, char *, size_t),
          ssize_t (*a3)(void *, const char *, size_t),
          int (*a4)(void *, off_t *, int), int (*a5)(void *)) {
  return __cpp2rust_fopencookie(a0, a1, a2, a3, a4, a5);
}
#endif
