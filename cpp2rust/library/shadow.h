// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions on the file of the passwords, without a namespace.
#ifndef CPP2RUST_LIBRARY_SHADOW_H
#define CPP2RUST_LIBRARY_SHADOW_H

#define setspent __system_setspent
#define endspent __system_endspent
#define getspent __system_getspent
#define getspnam __system_getspnam
#define sgetspent __system_sgetspent
#define fgetspent __system_fgetspent
#define putspent __system_putspent
#define getspent_r __system_getspent_r
#define getspnam_r __system_getspnam_r
#define sgetspent_r __system_sgetspent_r
#define fgetspent_r __system_fgetspent_r
#include_next <shadow.h>
#undef setspent
#undef endspent
#undef getspent
#undef getspnam
#undef sgetspent
#undef fgetspent
#undef putspent
#undef getspent_r
#undef getspnam_r
#undef sgetspent_r
#undef fgetspent_r

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 41 "shadow.h"
// Sets the number if there is one. Returns whether the field is valid, and
// moves to the next one.
static inline int __cpp2rust_shadow_number(char **line, long *number) {
  char *end;
  long value = strtol(*line, &end, 10);
  *number = end == *line ? -1 : value;
  if (*end == ':') {
    *line = end + 1;
    return 1;
  }
  *line = end;
  return *end == '\0';
}

// Returns 0 if the line, which this changes, isn't valid.
static inline int __cpp2rust_parse_shadow(char *line, struct spwd *entry) {
  line[strcspn(line, "\n")] = '\0';
  entry->sp_namp = line;
  char *password = strchr(line, ':');
  entry->sp_lstchg = entry->sp_min = entry->sp_max = -1;
  entry->sp_warn = entry->sp_inact = entry->sp_expire = -1;
  entry->sp_flag = ~0ul;
  if (password == NULL) {
    entry->sp_pwdp = NULL;
    return 0;
  }
  *password++ = '\0';
  entry->sp_pwdp = password;
  char *rest = strchr(password, ':');
  if (rest == NULL) {
    return 0;
  }
  *rest++ = '\0';
  long flag;
  if (!__cpp2rust_shadow_number(&rest, &entry->sp_lstchg) ||
      !__cpp2rust_shadow_number(&rest, &entry->sp_min) ||
      !__cpp2rust_shadow_number(&rest, &entry->sp_max)) {
    return 0;
  }
  if (*rest == '\0') {
    return 1;
  }
  if (!__cpp2rust_shadow_number(&rest, &entry->sp_warn) ||
      !__cpp2rust_shadow_number(&rest, &entry->sp_inact) ||
      !__cpp2rust_shadow_number(&rest, &entry->sp_expire) ||
      !__cpp2rust_shadow_number(&rest, &flag)) {
    return 0;
  }
  entry->sp_flag = flag == -1 ? ~0ul : (unsigned long)flag;
  return *rest == '\0';
}

#ifdef __cplusplus
extern "C" {
#endif
static inline int sgetspent_r(const char *string, struct spwd *entry,
                              char *buffer, size_t size, struct spwd **result) {
  *result = NULL;
  if (strlen(string) >= size) {
    errno = ERANGE;
    return ERANGE;
  }
  strcpy(buffer, string);
  if (__cpp2rust_parse_shadow(buffer, entry)) {
    *result = entry;
    return 0;
  }
  return errno;
}

static inline int fgetspent_r(FILE *stream, struct spwd *entry, char *buffer,
                              size_t size, struct spwd **result) {
  *result = NULL;
  if (size < 3) {
    errno = ERANGE;
    return ERANGE;
  }
  for (;;) {
    long start = ftell(stream);
    if (fgets(buffer, (int)size, stream) == NULL) {
      errno = ENOENT;
      return ENOENT;
    }
    size_t length = strlen(buffer);
    if (length + 1 == size && buffer[length - 1] != '\n') {
      fseek(stream, start, SEEK_SET);
      errno = ERANGE;
      return ERANGE;
    }
    char *line = buffer + strspn(buffer, " \t\n");
    if (*line != '\0' && *line != '#' && __cpp2rust_parse_shadow(line, entry)) {
      *result = entry;
      return 0;
    }
  }
}

static inline struct spwd *sgetspent(const char *string) {
  static char *buffer;
  static size_t capacity;
  static struct spwd entry;
  size_t size = strlen(string) + 1;
  if (size > capacity) {
    char *larger = (char *)realloc(buffer, size < 1024 ? 1024 : size);
    if (larger == NULL) {
      return NULL;
    }
    buffer = larger;
    capacity = size < 1024 ? 1024 : size;
  }
  strcpy(buffer, string);
  return __cpp2rust_parse_shadow(buffer, &entry) ? &entry : NULL;
}

static inline struct spwd *fgetspent(FILE *stream) {
  static char buffer[1024];
  static struct spwd entry;
  struct spwd *result;
  fgetspent_r(stream, &entry, buffer, sizeof buffer, &result);
  return result;
}
#ifdef __cplusplus
}
#endif

static FILE *__cpp2rust_shadow_file;

#ifdef __cplusplus
extern "C" {
#endif
static inline void endspent(void) {
  if (__cpp2rust_shadow_file) {
    fclose(__cpp2rust_shadow_file);
    __cpp2rust_shadow_file = NULL;
  }
}

static inline void setspent(void) {
  endspent();
  __cpp2rust_shadow_file = fopen("/etc/shadow", "re");
}

static inline int getspent_r(struct spwd *entry, char *buffer, size_t size,
                             struct spwd **result) {
  *result = NULL;
  if (!__cpp2rust_shadow_file) {
    setspent();
    if (!__cpp2rust_shadow_file) {
      return errno;
    }
  }
  return fgetspent_r(__cpp2rust_shadow_file, entry, buffer, size, result);
}

static inline struct spwd *getspent(void) {
  static char buffer[1024];
  static struct spwd entry;
  struct spwd *result;
  getspent_r(&entry, buffer, sizeof buffer, &result);
  return result;
}

static inline int getspnam_r(const char *name, struct spwd *entry, char *buffer,
                             size_t size, struct spwd **result) {
  *result = NULL;
  FILE *stream = fopen("/etc/shadow", "re");
  if (!stream) {
    return errno;
  }
  int old_errno = errno;
  int error;
  do {
    error = fgetspent_r(stream, entry, buffer, size, result);
  } while (error == 0 && strcmp(entry->sp_namp, name) != 0);
  fclose(stream);
  if (error) {
    *result = NULL;
  }
  if (error == ENOENT) {
    errno = old_errno;
    return 0;
  }
  return error;
}

static inline struct spwd *getspnam(const char *name) {
  static char buffer[1024];
  static struct spwd entry;
  struct spwd *result;
  getspnam_r(name, &entry, buffer, sizeof buffer, &result);
  return result;
}

static inline int putspent(const struct spwd *entry, FILE *stream) {
  const char *password = entry->sp_pwdp ? entry->sp_pwdp : "";
  if (!entry->sp_namp || strpbrk(entry->sp_namp, ":\n") ||
      strpbrk(password, ":\n")) {
    errno = EINVAL;
    return -1;
  }
  fprintf(stream, "%s:%s:", entry->sp_namp, password);
  long numbers[6] = {entry->sp_lstchg, entry->sp_min,   entry->sp_max,
                     entry->sp_warn,   entry->sp_inact, entry->sp_expire};
  for (int i = 0; i < 6; ++i) {
    if (numbers[i] != -1) {
      fprintf(stream, "%ld", numbers[i]);
    }
    fputc(':', stream);
  }
  if (entry->sp_flag != ~0ul) {
    fprintf(stream, "%ld", (long)entry->sp_flag);
  }
  return fputc('\n', stream) < 0 ? -1 : 0;
}
#ifdef __cplusplus
}
#endif
#endif
