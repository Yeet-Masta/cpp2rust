// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The stacks of objects of <obstack.h>, without a namespace. The sizes of the
// chunks are those of glibc.
#ifndef _OBSTACK_H
#define _OBSTACK_H 1

#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 19 "obstack.h"
#ifdef __cplusplus
extern "C" {
#endif

struct _obstack_chunk {
  char *limit;
  struct _obstack_chunk *prev;
  char contents[4];
};

struct obstack {
  long chunk_size;
  struct _obstack_chunk *chunk;
  char *object_base;
  char *next_free;
  char *chunk_limit;
  union {
    ptrdiff_t tempint;
    void *tempptr;
  } temp;
  int alignment_mask;
  void *(*chunkfun)(size_t);
  void *(*chunkfun_with_arg)(void *, size_t);
  void (*freefun)(void *);
  void (*freefun_with_arg)(void *, void *);
  void *extra_arg;
  unsigned use_extra_arg : 1;
  unsigned maybe_empty_object : 1;
  unsigned alloc_failed : 1;
};

__attribute__((weak)) void (*obstack_alloc_failed_handler)(void);
__attribute__((weak)) int obstack_exit_failure = EXIT_FAILURE;

static inline void __cpp2rust_obstack_failed(void) {
  fputs("memory exhausted\n", stderr);
  exit(obstack_exit_failure);
}

static inline struct _obstack_chunk *
__cpp2rust_obstack_allocate(struct obstack *stack, size_t size) {
  void *chunk = stack->use_extra_arg
                    ? stack->chunkfun_with_arg(stack->extra_arg, size)
                    : stack->chunkfun(size);
  if (chunk == NULL) {
    if (obstack_alloc_failed_handler != NULL) {
      obstack_alloc_failed_handler();
    }
    __cpp2rust_obstack_failed();
  }
  return (struct _obstack_chunk *)chunk;
}

static inline void __cpp2rust_obstack_release(struct obstack *stack,
                                              struct _obstack_chunk *chunk) {
  if (stack->use_extra_arg) {
    stack->freefun_with_arg(stack->extra_arg, chunk);
  } else {
    stack->freefun(chunk);
  }
}

// The address is aligned as the chunk is.
static inline char *__cpp2rust_obstack_align(struct _obstack_chunk *chunk,
                                             char *pointer, int mask) {
  char *base = (char *)chunk;
  return base + ((pointer - base + mask) & ~(ptrdiff_t)mask);
}

static inline int __cpp2rust_obstack_start(struct obstack *stack, int size,
                                           int alignment) {
  stack->chunk_size = size != 0 ? size : 4096 - 32;
  stack->alignment_mask = (alignment != 0 ? alignment : 16) - 1;
  struct _obstack_chunk *chunk =
      __cpp2rust_obstack_allocate(stack, (size_t)stack->chunk_size);
  stack->chunk = chunk;
  stack->object_base = __cpp2rust_obstack_align(
      chunk, (char *)chunk + offsetof(struct _obstack_chunk, contents),
      stack->alignment_mask);
  stack->next_free = stack->object_base;
  stack->chunk_limit = (char *)chunk + stack->chunk_size;
  chunk->limit = stack->chunk_limit;
  chunk->prev = NULL;
  stack->maybe_empty_object = 0;
  stack->alloc_failed = 0;
  return 1;
}

static inline int _obstack_begin(struct obstack *stack, int size, int alignment,
                                 void *(*allocate)(size_t),
                                 void (*release)(void *)) {
  stack->chunkfun = allocate;
  stack->freefun = release;
  stack->use_extra_arg = 0;
  return __cpp2rust_obstack_start(stack, size, alignment);
}

static inline int _obstack_begin_1(struct obstack *stack, int size,
                                   int alignment,
                                   void *(*allocate)(void *, size_t),
                                   void (*release)(void *, void *), void *arg) {
  stack->chunkfun_with_arg = allocate;
  stack->freefun_with_arg = release;
  stack->extra_arg = arg;
  stack->use_extra_arg = 1;
  return __cpp2rust_obstack_start(stack, size, alignment);
}

// Moves the object that grows to a new chunk with room for more bytes.
static inline void _obstack_newchunk(struct obstack *stack, int length) {
  struct _obstack_chunk *old = stack->chunk;
  long object_size = stack->next_free - stack->object_base;
  long new_size =
      object_size + length + (object_size >> 3) + stack->alignment_mask + 100;
  if (new_size < stack->chunk_size) {
    new_size = stack->chunk_size;
  }
  struct _obstack_chunk *chunk =
      __cpp2rust_obstack_allocate(stack, (size_t)new_size);
  stack->chunk = chunk;
  chunk->prev = old;
  stack->chunk_limit = (char *)chunk + new_size;
  chunk->limit = stack->chunk_limit;
  char *base = __cpp2rust_obstack_align(
      chunk, (char *)chunk + offsetof(struct _obstack_chunk, contents),
      stack->alignment_mask);
  memcpy(base, stack->object_base, (size_t)object_size);
  // The old chunk may have had no other object.
  if (!stack->maybe_empty_object &&
      stack->object_base ==
          __cpp2rust_obstack_align(
              old, (char *)old + offsetof(struct _obstack_chunk, contents),
              stack->alignment_mask)) {
    chunk->prev = old->prev;
    __cpp2rust_obstack_release(stack, old);
  }
  stack->object_base = base;
  stack->next_free = base + object_size;
  stack->maybe_empty_object = 0;
}

static inline int _obstack_allocated_p(struct obstack *stack, void *object) {
  struct _obstack_chunk *chunk = stack->chunk;
  while (chunk != NULL &&
         ((void *)chunk >= object || (void *)chunk->limit < object)) {
    chunk = chunk->prev;
  }
  return chunk != NULL;
}

static inline void __cpp2rust_obstack_free(struct obstack *stack,
                                           void *object) {
  struct _obstack_chunk *chunk = stack->chunk;
  while (chunk != NULL &&
         ((void *)chunk >= object || (void *)chunk->limit < object)) {
    struct _obstack_chunk *previous = chunk->prev;
    __cpp2rust_obstack_release(stack, chunk);
    chunk = previous;
    // The object before may be empty.
    stack->maybe_empty_object = 1;
  }
  if (chunk != NULL) {
    stack->object_base = stack->next_free = (char *)object;
    stack->chunk_limit = chunk->limit;
    stack->chunk = chunk;
  } else if (object != NULL) {
    abort();
  } else {
    stack->chunk = NULL;
  }
}

static inline int _obstack_memory_used(struct obstack *stack) {
  int size = 0;
  for (struct _obstack_chunk *chunk = stack->chunk; chunk != NULL;
       chunk = chunk->prev) {
    size += (int)(chunk->limit - (char *)chunk);
  }
  return size;
}

static inline int __cpp2rust_obstack_room(const struct obstack *stack) {
  return (int)(stack->chunk_limit - stack->next_free);
}

static inline void __cpp2rust_obstack_make_room(struct obstack *stack,
                                                int length) {
  if (__cpp2rust_obstack_room(stack) < length) {
    _obstack_newchunk(stack, length);
  }
}

static inline void __cpp2rust_obstack_blank(struct obstack *stack, int length) {
  if (length > 0) {
    __cpp2rust_obstack_make_room(stack, length);
  }
  stack->next_free += length;
}

static inline void __cpp2rust_obstack_grow(struct obstack *stack,
                                           const void *from, int length) {
  __cpp2rust_obstack_make_room(stack, length);
  memcpy(stack->next_free, from, (size_t)length);
  stack->next_free += length;
}

static inline void __cpp2rust_obstack_1grow(struct obstack *stack, char c) {
  __cpp2rust_obstack_make_room(stack, 1);
  *stack->next_free++ = c;
}

static inline void __cpp2rust_obstack_ptr_grow(struct obstack *stack,
                                               const void *pointer) {
  __cpp2rust_obstack_make_room(stack, sizeof(void *));
  *(const void **)stack->next_free = pointer;
  stack->next_free += sizeof(void *);
}

static inline void __cpp2rust_obstack_int_grow(struct obstack *stack, int n) {
  __cpp2rust_obstack_make_room(stack, sizeof(int));
  *(int *)stack->next_free = n;
  stack->next_free += sizeof(int);
}

static inline void *__cpp2rust_obstack_finish(struct obstack *stack) {
  char *object = stack->object_base;
  if (stack->next_free == object) {
    stack->maybe_empty_object = 1;
  }
  char *next = __cpp2rust_obstack_align(stack->chunk, stack->next_free,
                                        stack->alignment_mask);
  stack->next_free =
      next - (char *)stack->chunk > stack->chunk_limit - (char *)stack->chunk
          ? stack->chunk_limit
          : next;
  stack->object_base = stack->next_free;
  return object;
}

static inline void *__cpp2rust_obstack_alloc(struct obstack *stack,
                                             int length) {
  __cpp2rust_obstack_blank(stack, length);
  return __cpp2rust_obstack_finish(stack);
}

static inline void *__cpp2rust_obstack_copy(struct obstack *stack,
                                            const void *from, int length) {
  __cpp2rust_obstack_grow(stack, from, length);
  return __cpp2rust_obstack_finish(stack);
}

static inline void __cpp2rust_obstack_grow0(struct obstack *stack,
                                            const void *from, int length) {
  __cpp2rust_obstack_make_room(stack, length + 1);
  memcpy(stack->next_free, from, (size_t)length);
  stack->next_free += length;
  *stack->next_free++ = 0;
}

static inline void *__cpp2rust_obstack_copy0(struct obstack *stack,
                                             const void *from, int length) {
  __cpp2rust_obstack_grow0(stack, from, length);
  return __cpp2rust_obstack_finish(stack);
}

static inline int __cpp2rust_obstack_vprintf(struct obstack *stack,
                                             const char *format, va_list args) {
  char *text = NULL;
  int length = vasprintf(&text, format, args);
  if (length >= 0) {
    __cpp2rust_obstack_grow(stack, text, length);
    free(text);
  }
  return length;
}

static inline int __cpp2rust_obstack_printf(struct obstack *stack,
                                            const char *format, ...) {
  va_list args;
  va_start(args, format);
  int length = __cpp2rust_obstack_vprintf(stack, format, args);
  va_end(args);
  return length;
}

#ifdef __cplusplus
}
#endif

#define obstack_init(h)                                                        \
  _obstack_begin((h), 0, 0, (void *(*)(size_t))obstack_chunk_alloc,            \
                 (void (*)(void *))obstack_chunk_free)
#define obstack_begin(h, size)                                                 \
  _obstack_begin((h), (size), 0, (void *(*)(size_t))obstack_chunk_alloc,       \
                 (void (*)(void *))obstack_chunk_free)
#define obstack_specify_allocation(h, size, alignment, chunkfun, freefun)      \
  _obstack_begin((h), (size), (alignment), (void *(*)(size_t))(chunkfun),      \
                 (void (*)(void *))(freefun))
#define obstack_specify_allocation_with_arg(h, size, alignment, chunkfun,      \
                                            freefun, arg)                      \
  _obstack_begin_1((h), (size), (alignment),                                   \
                   (void *(*)(void *, size_t))(chunkfun),                      \
                   (void (*)(void *, void *))(freefun), (arg))
#define obstack_chunkfun(h, newchunkfun)                                       \
  ((void)((h)->chunkfun = (void *(*)(size_t))(newchunkfun)))
#define obstack_freefun(h, newfreefun)                                         \
  ((void)((h)->freefun = (void (*)(void *))(newfreefun)))

#define obstack_printf __cpp2rust_obstack_printf
#define obstack_vprintf __cpp2rust_obstack_vprintf

#define obstack_base(h) ((void *)(h)->object_base)
#define obstack_chunk_size(h) ((h)->chunk_size)
#define obstack_next_free(h) ((void *)(h)->next_free)
#define obstack_alignment_mask(h) ((h)->alignment_mask)
#define obstack_memory_used(h) _obstack_memory_used(h)
#define obstack_object_size(h) ((int)((h)->next_free - (h)->object_base))
#define obstack_room(h) __cpp2rust_obstack_room(h)
#define obstack_make_room(h, length) __cpp2rust_obstack_make_room(h, length)
#define obstack_empty_p(h)                                                     \
  ((h)->chunk->prev == 0 &&                                                    \
   (h)->next_free ==                                                           \
       __cpp2rust_obstack_align((h)->chunk,                                    \
                                (char *)(h)->chunk +                           \
                                    offsetof(struct _obstack_chunk, contents), \
                                (h)->alignment_mask))

#define obstack_grow(h, where, length) __cpp2rust_obstack_grow(h, where, length)
#define obstack_grow0(h, where, length)                                        \
  __cpp2rust_obstack_grow0(h, where, length)
#define obstack_1grow(h, c) __cpp2rust_obstack_1grow(h, c)
#define obstack_ptr_grow(h, pointer) __cpp2rust_obstack_ptr_grow(h, pointer)
#define obstack_int_grow(h, n) __cpp2rust_obstack_int_grow(h, n)
#define obstack_blank(h, length) __cpp2rust_obstack_blank(h, length)
#define obstack_alloc(h, length) __cpp2rust_obstack_alloc(h, length)
#define obstack_copy(h, where, length) __cpp2rust_obstack_copy(h, where, length)
#define obstack_copy0(h, where, length)                                        \
  __cpp2rust_obstack_copy0(h, where, length)
#define obstack_finish(h) __cpp2rust_obstack_finish(h)

#define obstack_1grow_fast(h, c) ((void)(*((h)->next_free)++ = (c)))
#define obstack_ptr_grow_fast(h, pointer)                                      \
  __cpp2rust_obstack_ptr_grow(h, pointer)
#define obstack_int_grow_fast(h, n) __cpp2rust_obstack_int_grow(h, n)
#define obstack_blank_fast(h, n) ((void)((h)->next_free += (n)))

// A pointer to it has to be one to a function, too.
#define obstack_free(h, object) __cpp2rust_obstack_free(h, object)

#endif
