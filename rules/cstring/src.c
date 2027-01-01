// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <string.h>
#include <strings.h>

void *f1(void *dst, const void *src, size_t n) { return memcpy(dst, src, n); }

void *f2(void *dst, int c, size_t n) { return memset(dst, c, n); }

int f3(const void *s1, const void *s2, size_t n) { return memcmp(s1, s2, n); }

void *f4(void *dst, const void *src, size_t n) { return memmove(dst, src, n); }

#ifndef __cplusplus
char *f5(const char *a0, int a1) { return (strchr)(a0, a1); }
#endif

size_t f7(const char *a0) { return strlen(a0); }

int f8(const char *a0, const char *a1) { return strcmp(a0, a1); }

int f9(const char *a0, const char *a1, size_t a2) {
  return strncmp(a0, a1, a2);
}

#ifndef __cplusplus
void *f10(const void *a0, int a1, size_t a2) { return (memchr)(a0, a1, a2); }
#endif

#ifndef __cplusplus
char *f11(const char *a0, int a1) { return (strrchr)(a0, a1); }
#endif

char *f15(const char *a0) { return strdup(a0); }

size_t f16(const char *a0, const char *a1) { return strcspn(a0, a1); }

size_t f17(const char *a0, const char *a1) { return strspn(a0, a1); }

#ifndef __cplusplus
char *f18(const char *a0, const char *a1) { return (strstr)(a0, a1); }
#endif

#ifndef __cplusplus
char *f21(const char *a0, const char *a1) { return (strpbrk)(a0, a1); }
#endif

#if defined(__linux__) && !defined(__cplusplus)
void *f24(const void *a0, int a1, size_t a2) { return memrchr(a0, a1, a2); }
#endif

int f27(const char *a0, const char *a1) { return strcasecmp(a0, a1); }

#if defined(__linux__)
char *f28(int errnum, char *buf, size_t buflen) {
  return strerror_r(errnum, buf, buflen);
}
#elif defined(__APPLE__)
int f28(int errnum, char *buf, size_t buflen) {
  return strerror_r(errnum, buf, buflen);
}
#else
#error "Unsupported platform for strerror_r"
#endif

char *f29(char *a0, const char *a1) { return strcpy(a0, a1); }

char *f30(char *a0, const char *a1, size_t a2) { return strncpy(a0, a1, a2); }

char *f31(char *a0, const char *a1) { return strcat(a0, a1); }

char *f32(char *a0, const char *a1, size_t a2) { return strncat(a0, a1, a2); }

int f33(const char *a0, const char *a1) { return (strcoll)(a0, a1); }

size_t f34(char *a0, const char *a1, size_t a2) {
  return (strxfrm)(a0, a1, a2);
}

size_t f35(const char *a0, size_t a1) { return (strnlen)(a0, a1); }

int f36(const char *a0, const char *a1, size_t a2) {
  return (strncasecmp)(a0, a1, a2);
}

char *f37(char *a0, const char *a1) { return (strtok)(a0, a1); }

char *f38(char *a0, const char *a1, char **a2) {
  return (strtok_r)(a0, a1, a2);
}

char *f39(char **a0, const char *a1) { return (strsep)(a0, a1); }

char *f40(int a0) { return (strerror)(a0); }

char *f41(int a0) { return (strsignal)(a0); }

char *f42(const char *a0, size_t a1) { return (strndup)(a0, a1); }

char *f43(char *a0, const char *a1) { return (stpcpy)(a0, a1); }

char *f44(char *a0, const char *a1, size_t a2) { return (stpncpy)(a0, a1, a2); }

int f45(const void *a0, const void *a1, size_t a2) {
  return (bcmp)(a0, a1, a2);
}

void f46(void *a0, size_t a1) { return (bzero)(a0, a1); }

void *f47(void *a0, const void *a1, size_t a2) { return (mempcpy)(a0, a1, a2); }

void *f48(void *a0, const void *a1, int a2, size_t a3) {
  return (memccpy)(a0, a1, a2, a3);
}

void *f49(const void *a0, size_t a1, const void *a2, size_t a3) {
  return (memmem)(a0, a1, a2, a3);
}

#ifndef __cplusplus
char *f50(const char *a0, const char *a1) { return (strcasestr)(a0, a1); }
#endif

#ifndef __cplusplus
char *f51(const char *a0, int a1) { return (strchrnul)(a0, a1); }
#endif

#if defined(__GLIBC__) && __GLIBC_PREREQ(2, 38)
size_t f56(char *a0, const char *a1, size_t a2) {
  return (strlcpy)(a0, a1, a2);
}

size_t f57(char *a0, const char *a1, size_t a2) {
  return (strlcat)(a0, a1, a2);
}
#endif

#if defined(__linux__) && !defined(__cplusplus)
void *f58(const void *a0, int a1) { return rawmemchr(a0, a1); }
#endif

#ifdef __linux__
void *f59(void *a0, size_t a1) { return memfrob(a0, a1); }
#endif

char *f66(const char *a0, int a1) { return (index)(a0, a1); }

char *f67(const char *a0, int a1) { return (rindex)(a0, a1); }

#if defined(__linux__) && !defined(__cplusplus)
char *f68(const char *a0) { return basename(a0); }
#endif
