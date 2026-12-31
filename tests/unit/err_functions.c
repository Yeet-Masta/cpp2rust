// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <err.h>, also through pointers.

#include <err.h>
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static void print(void (*f)(const char *, ...)) { f("%s %d", "message", 3); }

static void to_list(const char *format, ...) {
  va_list list;
  va_start(list, format);
  vwarnx(format, list);
  va_end(list);
}

// Prints the message after the name of the program.
static void show(int fd) {
  char text[256];
  ssize_t size = read(fd, text, sizeof(text) - 1);
  text[size] = '\0';
  printf("%s", strchr(text, ':'));
}

int main(void) {
  int fds[2];
  if (pipe(fds) != 0 || dup2(fds[1], STDERR_FILENO) < 0) {
    return 1;
  }
  print(warnx);
  fflush(stderr);
  show(fds[0]);
  errno = ENOENT;
  print(warn);
  show(fds[0]);
  errno = EACCES;
  warn(NULL);
  show(fds[0]);
  print(to_list);
  show(fds[0]);
  errx(0, "exit %c", 'x');
}
