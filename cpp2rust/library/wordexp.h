// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// wordexp_t is one of the program. Without a namespace.
#ifndef CPP2RUST_LIBRARY_WORDEXP_H
#define CPP2RUST_LIBRARY_WORDEXP_H

#define wordexp(words, result, flags) __system_wordexp(words, result, flags)
#define wordfree(result) __system_wordfree(result)
#include_next <wordexp.h>
#undef wordexp
#undef wordfree

#include <stdlib.h>
#include <string.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// Expands the words and keeps the result, whose words are the next ones, for
// the thread. The second returns null after the last one.
int __cpp2rust_wordexp(const char *words, int flags);
const char *__cpp2rust_next_word(void);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 31 "wordexp.h"
static inline void wordfree(wordexp_t *result) {
  for (size_t i = 0; result->we_wordv && i < result->we_wordc; ++i) {
    free(result->we_wordv[result->we_offs + i]);
  }
  free(result->we_wordv);
  result->we_wordv = 0;
  result->we_wordc = 0;
}

static inline int wordexp(const char *words, wordexp_t *result, int flags) {
  if (flags & WRDE_REUSE) {
    wordfree(result);
  }
  if (!(flags & WRDE_APPEND)) {
    result->we_wordc = 0;
    result->we_wordv = 0;
  }
  if (!(flags & WRDE_DOOFFS)) {
    result->we_offs = 0;
  }
  int status = __cpp2rust_wordexp(words, flags);
  if (status != 0) {
    return status;
  }
  const char *word = __cpp2rust_next_word();
  size_t used = result->we_offs + result->we_wordc;
  if (!result->we_wordv) {
    result->we_wordv = (char **)calloc(used + 1, sizeof(char *));
  }
  while (word) {
    result->we_wordv =
        (char **)realloc(result->we_wordv, (used + 2) * sizeof(char *));
    result->we_wordv[used++] = strdup(word);
    result->we_wordv[used] = 0;
    ++result->we_wordc;
    word = __cpp2rust_next_word();
  }
  return 0;
}

#endif
