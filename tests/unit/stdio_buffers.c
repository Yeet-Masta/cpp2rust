// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The buffers of the streams, and when the output is written.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static long size_of(const char *name) {
  FILE *f = fopen(name, "r");
  fseek(f, 0, SEEK_END);
  long size = ftell(f);
  fclose(f);
  return size;
}

static void at_exit(void) { printf("handler\n"); }

int main(void) {
  char name[] = "/tmp/cpp2rust_bufXXXXXX";
  int fd = mkstemp(name);
  FILE *f = fdopen(fd, "w+");
  // The output is in the buffer until it is full.
  fputs("hello", f);
  printf("%ld %ld\n", size_of(name), ftell(f));
  fflush(f);
  printf("%ld\n", size_of(name));
  for (int i = 0; i < 5000; ++i)
    fputc('a' + i % 26, f);
  printf("%ld\n", size_of(name));
  // Reads and writes at the same position.
  rewind(f);
  printf("%ld\n", size_of(name));
  printf("%c%c %ld\n", fgetc(f), fgetc(f), ftell(f));
  fseek(f, 0, SEEK_CUR);
  fputs("XY", f);
  fseek(f, 0, SEEK_SET);
  char line[10] = {0};
  printf("%s\n", fgets(line, 8, f));
  ungetc('!', f);
  printf("%c%c\n", fgetc(f), fgetc(f));
  // Seeks within and beyond what was read.
  fseek(f, 100, SEEK_SET);
  printf("%c %ld\n", fgetc(f), ftell(f));
  fseek(f, -1, SEEK_END);
  printf("%c %d %d %ld\n", fgetc(f), fgetc(f), feof(f) != 0, ftell(f));
  errno = 0;
  printf("%d", fseek(f, 0, 77));
  printf(" %d\n", errno == EINVAL);
  fclose(f);

  // By lines and without a buffer.
  f = fopen(name, "w");
  printf("%d\n", setvbuf(f, NULL, _IOLBF, 0));
  fputs("abc", f);
  printf("%ld ", size_of(name));
  fputs("d\ne", f);
  printf("%ld\n", size_of(name));
  setvbuf(f, NULL, _IONBF, 0);
  fputs("fgh", f);
  printf("%ld\n", size_of(name));
  fclose(f);
  printf("%ld\n", size_of(name));

  // The modes.
  f = fopen(name, "rbe");
  printf("%d\n", (fcntl(fileno(f), F_GETFD) & FD_CLOEXEC) != 0);
  // The descriptor is after what the stream has read.
  char c;
  fgetc(f);
  printf("%zd\n", read(fileno(f), &c, 1));
  fflush(f);
  printf("%zd %c\n", read(fileno(f), &c, 1), c);
  fclose(f);
  errno = 0;
  printf("%d %d\n", fopen(name, "q") == NULL, errno == EINVAL);
  f = fopen(name, "r?");
  printf("%d\n", f != NULL);
  f = freopen(name, "a", f);
  fputs("end", f);
  fclose(f);
  printf("%ld\n", size_of(name));

  // A stream that can't be written.
  f = fopen("/dev/full", "w");
  printf("%d ", fputs("x", f));
  printf("%d %d\n", fflush(f), ferror(f) != 0);
  fclose(f);
  f = fopen("/dev/full", "w");
  fputs("x", f);
  printf("%d\n", fclose(f));
  f = fopen(name, "r");
  printf("%d %d\n", fputs("x", f), ferror(f) != 0);
  fclose(f);

  // A child has a copy of the buffer.
  printf("twice\n");
  pid_t child = fork();
  if (child == 0) {
    printf("child\n");
    exit(0);
  }
  waitpid(child, NULL, 0);
  fflush(stdout);
  child = fork();
  if (child == 0) {
    printf("lost\n");
    _exit(0);
  }
  waitpid(child, NULL, 0);
  write(1, "first\n", 6);
  printf("second\n");
  write(1, "before\n", 7);
  atexit(at_exit);
  f = fopen(name, "w");
  fputs("not closed", f);
  unlink(name);
  return 0;
}
