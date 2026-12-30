// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <wchar.h>

static void out(const char *fmt, ...) {
  va_list ap;
  va_start(ap, fmt);
  vprintf(fmt, ap);
  va_end(ap);
}

static int bounded(char *buf, size_t n, const char *f, ...) {
  va_list ap, copy;
  va_start(ap, f);
  va_copy(copy, ap);
  int need = vsnprintf(NULL, 0, f, copy);
  va_end(copy);
  int same = vsnprintf(buf, n, f, ap);
  va_end(ap);
  return need == same ? need : -1;
}

/* Hands its va_list to another function. */
static void vlog(FILE *to, const char *level, const char *f, va_list ap) {
  fprintf(to, "[%s] ", level);
  vfprintf(to, f, ap);
  fputc('\n', to);
}

static void info(const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  vlog(stdout, "info", f, ap);
  va_end(ap);
}

static char *allocated(const char *f, ...) {
  char *text = NULL;
  va_list ap;
  va_start(ap, f);
  int len = vasprintf(&text, f, ap);
  va_end(ap);
  return len < 0 ? NULL : text;
}

static int unbounded(char *buf, const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  int len = vsprintf(buf, f, ap);
  va_end(ap);
  return len;
}

static void to_fd(int fd, const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  vdprintf(fd, f, ap);
  va_end(ap);
}

static int scan(const char *s, const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  int n = vsscanf(s, f, ap);
  va_end(ap);
  return n;
}

static int scan_file(FILE *file, const char *f, ...) {
  va_list ap;
  va_start(ap, f);
  int n = vfscanf(file, f, ap);
  va_end(ap);
  return n;
}

/* The first arguments are read before the rest are formatted. */
static void prefixed(int n, ...) {
  va_list ap;
  va_start(ap, n);
  int sum = 0;
  for (int i = 0; i < n; ++i) {
    sum += va_arg(ap, int);
  }
  const char *f = va_arg(ap, const char *);
  printf("%d: ", sum);
  vprintf(f, ap);
  va_end(ap);
}

int main(void) {
  out("%d %s %.2f %c%%\n", 1, "two", 3.0, '4');
  out("%5d|%-5d|%05d|%+d|%x|%#o\n", 1, 2, 3, 4, 255u, 8u);
  out("%ld %llu %hhd %zu\n", -5L, 18446744073709551615ull, 300, sizeof(int));
  out("%.3s|%*d|%-*s|\n", "abcdef", 6, 42, 4, "x");
  out("%ls %s\n", L"wide", (unsigned char *)"bytes");
  out("nothing\n");

  char buf[8];
  int len = bounded(buf, sizeof buf, "%s-%05ld", "abc", 42L);
  printf("%d %s\n", len, buf);
  info("%s has %d items", "list", 3);

  char *text = allocated("%d+%d=%d", 1, 2, 3);
  puts(text);
  free(text);
  if (asprintf(&text, "<%s>", "hello") > 0) {
    puts(text);
    free(text);
  }
  char big[32];
  len = unbounded(big, "%g %s", 0.5, "end");
  printf("%d %s\n", len, big);
  int seen = 0;
  out("abc%n def\n", &seen);
  printf("%d\n", seen);
  fflush(stdout);
  to_fd(1, "%s\n", "direct");

  int x;
  double d;
  char w[8];
  len = scan("12 word 2.5", "%d %7s %lf", &x, w, &d);
  printf("%d %d %s %.1f\n", len, x, w, d);
  FILE *f = tmpfile();
  fputs("7,8", f);
  rewind(f);
  int y;
  len = scan_file(f, "%d,%d", &x, &y);
  printf("%d %d %d\n", len, x, y);
  fclose(f);
  prefixed(2, 10, 20, "%s %d\n", "after", 30);
  return 0;
}
