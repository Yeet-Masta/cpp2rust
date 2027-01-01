// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions on the tables of mounted file systems, without a namespace.
#ifndef CPP2RUST_LIBRARY_MNTENT_H
#define CPP2RUST_LIBRARY_MNTENT_H

#define setmntent(file, mode) __system_setmntent(file, mode)
#define getmntent(stream) __system_getmntent(stream)
#define getmntent_r(stream, result, buffer, size)                              \
  __system_getmntent_r(stream, result, buffer, size)
#define addmntent(stream, entry) __system_addmntent(stream, entry)
#define endmntent(stream) __system_endmntent(stream)
#define hasmntopt(entry, option) __system_hasmntopt(entry, option)
#include_next <mntent.h>
#undef setmntent
#undef getmntent
#undef getmntent_r
#undef addmntent
#undef endmntent
#undef hasmntopt

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 31 "mntent.h"
// Ends the next field of the line, without its octal escapes.
static inline char *__cpp2rust_mount_field(char **line) {
  char *from = *line + strspn(*line, " \t");
  char *field = from;
  char *to = from;
  while (*from && *from != ' ' && *from != '\t') {
    if (from[0] == '\\' && from[1] >= '0' && from[1] <= '3' && from[2] >= '0' &&
        from[2] <= '7' && from[3] >= '0' && from[3] <= '7') {
      *to++ =
          (char)((from[1] - '0') * 64 + (from[2] - '0') * 8 + from[3] - '0');
      from += 4;
    } else if (from[0] == '\\' && from[1] == '\\') {
      *to++ = '\\';
      from += 2;
    } else {
      *to++ = *from++;
    }
  }
  *line = *from ? from + 1 : from;
  *to = '\0';
  return field;
}

static inline void __cpp2rust_write_mount_field(FILE *stream,
                                                const char *field) {
  for (; *field; ++field) {
    if (strchr(" \t\n\\", *field)) {
      fprintf(stream, "\\%03o", (unsigned char)*field);
    } else {
      fputc(*field, stream);
    }
  }
}

#ifdef __cplusplus
extern "C" {
#endif
static inline FILE *setmntent(const char *file, const char *mode) {
  return fopen(file, mode);
}

static inline int endmntent(FILE *stream) {
  if (stream) {
    fclose(stream);
  }
  return 1;
}

static inline struct mntent *getmntent_r(FILE *stream, struct mntent *result,
                                         char *buffer, int size) {
  for (;;) {
    if (!fgets(buffer, size, stream)) {
      return NULL;
    }
    char *end = strchr(buffer, '\n');
    if (end) {
      *end = '\0';
    } else {
      int c;
      while ((c = fgetc(stream)) != EOF && c != '\n') {
      }
    }
    char *line = buffer + strspn(buffer, " \t");
    if (!*line || *line == '#') {
      continue;
    }
    result->mnt_fsname = __cpp2rust_mount_field(&line);
    result->mnt_dir = __cpp2rust_mount_field(&line);
    result->mnt_type = __cpp2rust_mount_field(&line);
    result->mnt_opts = __cpp2rust_mount_field(&line);
    result->mnt_freq = atoi(line);
    line += strspn(line, " \t");
    line += strcspn(line, " \t");
    result->mnt_passno = atoi(line);
    return result;
  }
}

static inline struct mntent *getmntent(FILE *stream) {
  static struct mntent entry;
  static char buffer[4096];
  return getmntent_r(stream, &entry, buffer, sizeof buffer);
}

static inline int addmntent(FILE *stream, const struct mntent *entry) {
  if (fseek(stream, 0, SEEK_END)) {
    return 1;
  }
  __cpp2rust_write_mount_field(stream, entry->mnt_fsname);
  fputc(' ', stream);
  __cpp2rust_write_mount_field(stream, entry->mnt_dir);
  fputc(' ', stream);
  __cpp2rust_write_mount_field(stream, entry->mnt_type);
  fputc(' ', stream);
  __cpp2rust_write_mount_field(stream, entry->mnt_opts);
  fprintf(stream, " %d %d\n", entry->mnt_freq, entry->mnt_passno);
  return fflush(stream) ? 1 : 0;
}

static inline char *hasmntopt(const struct mntent *entry, const char *option) {
  size_t size = strlen(option);
  for (char *rest = entry->mnt_opts; (rest = strstr(rest, option));) {
    if ((rest == entry->mnt_opts || rest[-1] == ',') &&
        (rest[size] == '\0' || rest[size] == '=' || rest[size] == ',')) {
      return rest;
    }
    rest = strchr(rest, ',');
    if (!rest) {
      break;
    }
    ++rest;
  }
  return NULL;
}
#ifdef __cplusplus
}
#endif
#endif
