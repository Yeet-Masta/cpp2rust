// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The walk of a tree of files, which here never changes the directory of the
// process. Without a namespace.
#ifndef _FTS_H
#define _FTS_H 1

#include <dirent.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>

#pragma GCC system_header
#define FTS_COMFOLLOW 0x0001
#define FTS_LOGICAL 0x0002
#define FTS_NOCHDIR 0x0004
#define FTS_NOSTAT 0x0008
#define FTS_PHYSICAL 0x0010
#define FTS_SEEDOT 0x0020
#define FTS_XDEV 0x0040
#define FTS_WHITEOUT 0x0080
#define FTS_OPTIONMASK 0x00ff
#define FTS_NAMEONLY 0x0100
#define FTS_STOP 0x0200

#define FTS_ROOTPARENTLEVEL -1
#define FTS_ROOTLEVEL 0

#define FTS_D 1
#define FTS_DC 2
#define FTS_DEFAULT 3
#define FTS_DNR 4
#define FTS_DOT 5
#define FTS_DP 6
#define FTS_ERR 7
#define FTS_F 8
#define FTS_INIT 9
#define FTS_NS 10
#define FTS_NSOK 11
#define FTS_SL 12
#define FTS_SLNONE 13
#define FTS_W 14

#define FTS_AGAIN 1
#define FTS_FOLLOW 2
#define FTS_NOINSTR 3
#define FTS_SKIP 4

// Not a system header, even if one includes it.
# 54 "fts.h"
typedef struct _ftsent {
  struct _ftsent *fts_cycle;
  struct _ftsent *fts_parent;
  struct _ftsent *fts_link;
  long fts_number;
  void *fts_pointer;
  char *fts_accpath;
  char *fts_path;
  int fts_errno;
  unsigned short fts_pathlen;
  unsigned short fts_namelen;
  ino_t fts_ino;
  dev_t fts_dev;
  nlink_t fts_nlink;
  short fts_level;
  unsigned short fts_info;
  unsigned short fts_instr;
  struct stat *fts_statp;
  struct stat __stat;
  // glibc allocates the rest of the name after the struct.
  char fts_name[256];
} FTSENT;

typedef struct {
  struct _ftsent *fts_cur;
  // The entries that fts_children read.
  struct _ftsent *fts_child;
  dev_t fts_dev;
  int (*fts_compar)(const FTSENT **, const FTSENT **);
  int fts_options;
} FTS;

#ifdef __USE_LARGEFILE64
#define FTS64 FTS
#define FTSENT64 FTSENT
#define fts64_open fts_open
#define fts64_read fts_read
#define fts64_children fts_children
#define fts64_set fts_set
#define fts64_close fts_close
#endif

static inline FTSENT *__cpp2rust_fts_entry(FTSENT *parent, const char *name) {
  FTSENT *entry = (FTSENT *)calloc(1, sizeof(FTSENT));
  size_t start = 0;
  if (parent->fts_path) {
    start = strlen(parent->fts_path);
    if (start > 0 && parent->fts_path[start - 1] == '/') {
      --start;
    }
  }
  entry->fts_path = (char *)malloc(start + strlen(name) + 2);
  if (parent->fts_path) {
    memcpy(entry->fts_path, parent->fts_path, start);
    entry->fts_path[start++] = '/';
  }
  strcpy(entry->fts_path + start, name);
  strncpy(entry->fts_name, name, sizeof entry->fts_name - 1);
  entry->fts_accpath = entry->fts_path;
  entry->fts_pathlen = (unsigned short)strlen(entry->fts_path);
  entry->fts_namelen = (unsigned short)strlen(entry->fts_name);
  entry->fts_parent = parent;
  entry->fts_level = (short)(parent->fts_level + 1);
  entry->fts_instr = FTS_NOINSTR;
  entry->fts_statp = &entry->__stat;
  return entry;
}

static inline void __cpp2rust_fts_free(FTSENT *entry) {
  free(entry->fts_path);
  free(entry);
}

static inline void __cpp2rust_fts_free_list(FTSENT *entry) {
  while (entry) {
    FTSENT *next = entry->fts_link;
    __cpp2rust_fts_free(entry);
    entry = next;
  }
}

static inline unsigned short __cpp2rust_fts_stat(FTS *fts, FTSENT *entry,
                                                 int follow) {
  struct stat *info = entry->fts_statp;
  entry->fts_errno = 0;
  if ((fts->fts_options & FTS_LOGICAL) || follow) {
    if (stat(entry->fts_accpath, info)) {
      int error = errno;
      if (lstat(entry->fts_accpath, info) == 0) {
        errno = 0;
        return FTS_SLNONE;
      }
      entry->fts_errno = error;
      *info = (struct stat){};
      return FTS_NS;
    }
  } else if (lstat(entry->fts_accpath, info)) {
    entry->fts_errno = errno;
    *info = (struct stat){};
    return FTS_NS;
  }
  if (S_ISDIR(info->st_mode)) {
    entry->fts_dev = info->st_dev;
    entry->fts_ino = info->st_ino;
    entry->fts_nlink = info->st_nlink;
    if (strcmp(entry->fts_name, ".") == 0 ||
        strcmp(entry->fts_name, "..") == 0) {
      return FTS_DOT;
    }
    for (FTSENT *dir = entry->fts_parent; dir->fts_level >= FTS_ROOTLEVEL;
         dir = dir->fts_parent) {
      if (dir->fts_ino == entry->fts_ino && dir->fts_dev == entry->fts_dev) {
        entry->fts_cycle = dir;
        return FTS_DC;
      }
    }
    return FTS_D;
  }
  if (S_ISLNK(info->st_mode)) {
    return FTS_SL;
  }
  return S_ISREG(info->st_mode) ? FTS_F : FTS_DEFAULT;
}

// Merges the halves of a list once they are sorted.
static inline FTSENT *__cpp2rust_fts_sort(FTS *fts, FTSENT *list,
                                          size_t count) {
  if (count < 2 || !fts->fts_compar) {
    return list;
  }
  FTSENT *last = list;
  for (size_t i = 1; i < count / 2; ++i) {
    last = last->fts_link;
  }
  const FTSENT *b = last->fts_link;
  last->fts_link = NULL;
  const FTSENT *a = __cpp2rust_fts_sort(fts, list, count / 2);
  b = __cpp2rust_fts_sort(fts, (FTSENT *)b, count - count / 2);
  FTSENT *sorted = NULL;
  last = NULL;
  while (a && b) {
    FTSENT *next;
    if (fts->fts_compar(&a, &b) <= 0) {
      next = (FTSENT *)a;
      a = a->fts_link;
    } else {
      next = (FTSENT *)b;
      b = b->fts_link;
    }
    if (last) {
      last->fts_link = next;
    } else {
      sorted = next;
    }
    last = next;
  }
  last->fts_link = (FTSENT *)(a ? a : b);
  return sorted;
}

// The entries of the current directory, without their status if only_names.
static inline FTSENT *__cpp2rust_fts_build(FTS *fts, int only_names, int read) {
  FTSENT *dir = fts->fts_cur;
  DIR *stream = opendir(dir->fts_accpath);
  if (!stream) {
    if (read) {
      dir->fts_info = FTS_DNR;
      dir->fts_errno = errno;
    }
    return NULL;
  }
  int no_stat =
      (fts->fts_options & FTS_NOSTAT) && (fts->fts_options & FTS_PHYSICAL);
  FTSENT *head = NULL;
  FTSENT *tail = NULL;
  size_t count = 0;
  for (struct dirent *file; (file = readdir(stream));) {
    if (!(fts->fts_options & FTS_SEEDOT) &&
        (strcmp(file->d_name, ".") == 0 || strcmp(file->d_name, "..") == 0)) {
      continue;
    }
    FTSENT *entry = __cpp2rust_fts_entry(dir, file->d_name);
    // Those of DT_UNKNOWN and DT_DIR may be directories.
    if (only_names || (no_stat && file->d_type != 0 && file->d_type != 4)) {
      entry->fts_info = FTS_NSOK;
    } else {
      entry->fts_info = __cpp2rust_fts_stat(fts, entry, 0);
    }
    if (tail) {
      tail->fts_link = entry;
    } else {
      head = entry;
    }
    tail = entry;
    ++count;
  }
  closedir(stream);
  if (!head && read) {
    dir->fts_info = FTS_DP;
  }
  return __cpp2rust_fts_sort(fts, head, count);
}

#ifdef __cplusplus
extern "C" {
#endif
static inline FTS *fts_open(char *const *paths, int options,
                            int (*compare)(const FTSENT **, const FTSENT **)) {
  if (options & ~FTS_OPTIONMASK) {
    errno = EINVAL;
    return NULL;
  }
  for (size_t i = 0; paths[i]; ++i) {
    if (!*paths[i]) {
      errno = ENOENT;
      return NULL;
    }
  }
  FTS *fts = (FTS *)calloc(1, sizeof(FTS));
  fts->fts_compar = compare;
  fts->fts_options = options;
  FTSENT *parent = (FTSENT *)calloc(1, sizeof(FTSENT));
  parent->fts_level = FTS_ROOTPARENTLEVEL;
  FTSENT *head = NULL;
  FTSENT *tail = NULL;
  size_t count = 0;
  for (; paths[count]; ++count) {
    FTSENT *entry = __cpp2rust_fts_entry(parent, paths[count]);
    entry->fts_info = __cpp2rust_fts_stat(fts, entry, options & FTS_COMFOLLOW);
    if (entry->fts_info == FTS_DOT) {
      entry->fts_info = FTS_D;
    }
    if (tail) {
      tail->fts_link = entry;
    } else {
      head = entry;
    }
    tail = entry;
  }
  // What fts_read starts after.
  fts->fts_cur = __cpp2rust_fts_entry(parent, "");
  fts->fts_cur->fts_info = FTS_INIT;
  fts->fts_cur->fts_link = __cpp2rust_fts_sort(fts, head, count);
  return fts;
}

static inline FTSENT *fts_read(FTS *fts) {
  FTSENT *entry = fts->fts_cur;
  if (!entry || (fts->fts_options & FTS_STOP)) {
    return NULL;
  }
  int instr = entry->fts_instr;
  entry->fts_instr = FTS_NOINSTR;
  if (instr == FTS_AGAIN) {
    entry->fts_info = __cpp2rust_fts_stat(fts, entry, 0);
    return entry;
  }
  if (instr == FTS_FOLLOW &&
      (entry->fts_info == FTS_SL || entry->fts_info == FTS_SLNONE)) {
    entry->fts_info = __cpp2rust_fts_stat(fts, entry, 1);
    return entry;
  }
  if (entry->fts_info == FTS_D) {
    if (instr == FTS_SKIP ||
        ((fts->fts_options & FTS_XDEV) && entry->fts_dev != fts->fts_dev)) {
      __cpp2rust_fts_free_list(fts->fts_child);
      fts->fts_child = NULL;
      entry->fts_info = FTS_DP;
      return entry;
    }
    if (fts->fts_child && (fts->fts_options & FTS_NAMEONLY)) {
      fts->fts_options &= ~FTS_NAMEONLY;
      __cpp2rust_fts_free_list(fts->fts_child);
      fts->fts_child = NULL;
    }
    if (!fts->fts_child) {
      fts->fts_child = __cpp2rust_fts_build(fts, 0, 1);
      if (!fts->fts_child) {
        return entry;
      }
    }
    fts->fts_cur = fts->fts_child;
    fts->fts_child = NULL;
    return fts->fts_cur;
  }
  for (;;) {
    FTSENT *previous = entry;
    entry = previous->fts_link;
    if (!entry) {
      entry = previous->fts_parent;
      __cpp2rust_fts_free(previous);
      if (entry->fts_level == FTS_ROOTPARENTLEVEL) {
        __cpp2rust_fts_free(entry);
        errno = 0;
        fts->fts_cur = NULL;
        return NULL;
      }
      entry->fts_info = entry->fts_errno ? FTS_ERR : FTS_DP;
      break;
    }
    __cpp2rust_fts_free(previous);
    if (entry->fts_level == FTS_ROOTLEVEL) {
      // The entries are sorted by their paths.
      char *last = strrchr(entry->fts_name, '/');
      if (last && (last != entry->fts_name || last[1])) {
        size_t size = strlen(last + 1);
        memmove(entry->fts_name, last + 1, size + 1);
        entry->fts_namelen = (unsigned short)size;
      }
      fts->fts_dev = entry->fts_dev;
      break;
    }
    if (entry->fts_instr == FTS_SKIP) {
      continue;
    }
    if (entry->fts_instr == FTS_FOLLOW) {
      entry->fts_info = __cpp2rust_fts_stat(fts, entry, 1);
      entry->fts_instr = FTS_NOINSTR;
    }
    break;
  }
  fts->fts_cur = entry;
  return entry;
}

static inline FTSENT *fts_children(FTS *fts, int instr) {
  if (instr != 0 && instr != FTS_NAMEONLY) {
    errno = EINVAL;
    return NULL;
  }
  errno = 0;
  FTSENT *entry = fts->fts_cur;
  if (!entry || (fts->fts_options & FTS_STOP)) {
    return NULL;
  }
  if (entry->fts_info == FTS_INIT) {
    return entry->fts_link;
  }
  if (entry->fts_info != FTS_D) {
    return NULL;
  }
  __cpp2rust_fts_free_list(fts->fts_child);
  if (instr == FTS_NAMEONLY) {
    fts->fts_options |= FTS_NAMEONLY;
  }
  fts->fts_child = __cpp2rust_fts_build(fts, instr == FTS_NAMEONLY, 0);
  return fts->fts_child;
}

static inline int fts_set(FTS *fts, FTSENT *entry, int instr) {
  (void)fts;
  if (instr < 0 || instr > FTS_SKIP) {
    errno = EINVAL;
    return 1;
  }
  entry->fts_instr = (unsigned short)instr;
  return 0;
}

static inline int fts_close(FTS *fts) {
  FTSENT *entry = fts->fts_cur;
  while (entry) {
    FTSENT *next = entry->fts_link ? entry->fts_link : entry->fts_parent;
    __cpp2rust_fts_free(entry);
    entry = next;
  }
  __cpp2rust_fts_free_list(fts->fts_child);
  free(fts);
  return 0;
}
#ifdef __cplusplus
}
#endif
#endif
