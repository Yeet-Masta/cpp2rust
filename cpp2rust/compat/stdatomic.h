// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifdef __cplusplus
#include_next <stdatomic.h>
#elif !defined(CPP2RUST_STDATOMIC_H)
#define CPP2RUST_STDATOMIC_H

// The flag is a struct there, whose field has no rule.
#define atomic_flag cpp2rust_atomic_flag
#include_next <stdatomic.h>
#undef atomic_flag
typedef _Atomic(_Bool) atomic_flag;

#undef ATOMIC_FLAG_INIT
#define ATOMIC_FLAG_INIT 0
#undef atomic_flag_test_and_set
#define atomic_flag_test_and_set(object) atomic_exchange(object, 1)
#undef atomic_flag_test_and_set_explicit
#define atomic_flag_test_and_set_explicit(object, order)                       \
  atomic_exchange_explicit(object, 1, order)
#undef atomic_flag_clear
#define atomic_flag_clear(object) atomic_store(object, 0)
#undef atomic_flag_clear_explicit
#define atomic_flag_clear_explicit(object, order)                              \
  atomic_store_explicit(object, 0, order)
#endif
