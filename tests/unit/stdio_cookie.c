// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Streams whose contents the program has.
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct text {
  char bytes[10000];
  size_t size;
  size_t position;
  int is_closed;
};

static ssize_t read_text(void *cookie, char *to, size_t size) {
  struct text *text = cookie;
  size_t rest = text->size - text->position;
  if (size > rest)
    size = rest;
  if (size > 100)
    size = 100;
  memcpy(to, text->bytes + text->position, size);
  text->position += size;
  return size;
}

static ssize_t write_text(void *cookie, const char *from, size_t size) {
  struct text *text = cookie;
  if (text->position + size > sizeof(text->bytes))
    return 0;
  memcpy(text->bytes + text->position, from, size);
  text->position += size;
  if (text->position > text->size)
    text->size = text->position;
  return size;
}

static int seek_text(void *cookie, off_t *offset, int whence) {
  struct text *text = cookie;
  off_t position = *offset;
  if (whence == SEEK_CUR)
    position += text->position;
  if (whence == SEEK_END)
    position += text->size;
  if (position < 0 || position > (off_t)text->size)
    return -1;
  *offset = text->position = position;
  return 0;
}

static int close_text(void *cookie) {
  ((struct text *)cookie)->is_closed = 1;
  return 0;
}

int main(void) {
  struct text *text = calloc(1, sizeof(struct text));
  cookie_io_functions_t functions = {
      .read = read_text,
      .write = write_text,
      .seek = seek_text,
      .close = close_text,
  };
  FILE *f = fopencookie(text, "w+", functions);
  for (int i = 0; i < 100; ++i)
    fprintf(f, "line %d\n", i);
  printf("%zu\n", text->size);
  fflush(f);
  printf("%zu %ld\n", text->size, ftell(f));
  rewind(f);
  char line[100];
  int count = 0;
  while (fgets(line, sizeof(line), f))
    ++count;
  printf("%d %s%d %d\n", count, line, feof(f) != 0, ferror(f));
  printf("%d\n", fseek(f, 5, SEEK_SET));
  printf("%c %ld\n", fgetc(f), ftell(f));
  printf("%d\n", fseek(f, -3, SEEK_END));
  printf("%s", fgets(line, sizeof(line), f));
  printf("%d\n", fseek(f, -1, SEEK_SET) == -1);
  printf("%d %d\n", fclose(f), text->is_closed);

  // Without some of the functions.
  f = fopencookie(text, "r", (cookie_io_functions_t){.read = read_text});
  printf("%d\n", fseek(f, 0, SEEK_SET));
  printf("%d\n", fgetc(f));
  printf("%d\n", fclose(f));
  f = fopencookie(text, "w", (cookie_io_functions_t){.write = write_text});
  for (int i = 0; i < 20000; ++i)
    fputc('a', f);
  printf("%d %d\n", ferror(f) != 0, fclose(f));
  free(text);
  return 0;
}
