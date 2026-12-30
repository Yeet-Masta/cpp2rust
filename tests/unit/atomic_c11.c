// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdatomic.h>
#include <stdio.h>
struct S {
  _Atomic int refs;
  _Atomic(struct S *) next;
  atomic_bool on;
};
static _Atomic unsigned char small = 250;
static int arr[4] = {1, 2, 3, 4};
_Atomic double d = 1.5;
atomic_long total = 3;
static int get(const _Atomic int *p) {
  return *p + atomic_load_explicit(p, memory_order_acquire);
}
int main(void) {
  small += 10;
  printf("%d\n", small);
  small--;
  --small;
  printf("%d ", small);
  printf("%d\n", small++);
  d *= 3;
  d -= 0.5;
  printf("%g\n", d);
  struct S s = {1, NULL, 0}, t;
  atomic_init(&t.refs, 5);
  atomic_init(&t.next, &s);
  t.on = 1;
  s.next = &t;
  printf("%d %d %d\n", s.next->refs, atomic_fetch_sub(&t.refs, 1),
         t.on && !s.on);
  int k = (s.refs = 9);
  s.refs <<= 2;
  s.refs |= 3;
  s.refs %= 10;
  printf("%d %d %d\n", k, s.refs, get(&t.refs));
  _Atomic(int *) p = arr;
  p++;
  p++;
  p++;
  printf("%d ", *p);
  --p;
  printf("%d %d\n", *p, *atomic_fetch_add(&p, 1));
  total /= 2;
  total = total + small;
  printf("%ld\n", total);
  atomic_flag f = ATOMIC_FLAG_INIT;
  while (atomic_flag_test_and_set(&f)) {
  }
  atomic_flag_clear(&f);
  if (!atomic_flag_test_and_set_explicit(&f, memory_order_acquire))
    printf("ok\n");
  int e = 1;
  while (!atomic_compare_exchange_weak(&s.refs, &e, e + 1)) {
  }
  printf("%d\n", s.refs);
  return 0;
}
