// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
int main(void) {
  int x = 1;
  __atomic_store_n(&x, 5, __ATOMIC_RELEASE);
  int y = __atomic_load_n(&x, __ATOMIC_ACQUIRE);
  __atomic_fetch_add(&x, 3, __ATOMIC_SEQ_CST);
  int z = __atomic_add_fetch(&x, 1, __ATOMIC_RELAXED);
  int old = __sync_fetch_and_add(&x, 10);
  int e = 19;
  int ok = __atomic_compare_exchange_n(&x, &e, 100, 0, 5, 5);
  int ok2 = __sync_bool_compare_and_swap(&x, 100, 7);
  __sync_synchronize();
  __atomic_thread_fence(5);
  int v = __sync_val_compare_and_swap(&x, 7, 8),
      w = __atomic_exchange_n(&x, 2, 5);
  unsigned q = 0xf0;
  __atomic_fetch_and(&q, 0x3c, 5);
  __sync_fetch_and_or(&q, 1);
  __atomic_fetch_nand(&q, 3, 5);
  __atomic_xor_fetch(&q, 5, 5);
  int l = 3, r;
  __atomic_load(&l, &r, 5);
  __atomic_store(&l, &x, 5);
  __sync_lock_test_and_set(&l, 9);
  __sync_lock_release(&r);
  printf("%d %d %d %d %d %d %d %u %d %d %d\n", x, y, z, old, ok, ok2, v + w, q,
         l, r, e);
  return 0;
}
