// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <pthread.h>
#include <stdio.h>
static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static int n;
static void *work(void *p) {
  for (int i = 0; i < 100; i++) {
    pthread_mutex_lock(&m);
    n += *(int *)p;
    pthread_mutex_unlock(&m);
  }
  return p;
}
int main(void) {
  pthread_t t[2];
  int a[2] = {1, 2};
  for (int i = 0; i < 2; i++)
    pthread_create(&t[i], NULL, work, &a[i]);
  void *r;
  for (int i = 0; i < 2; i++)
    pthread_join(t[i], &r);
  printf("%d %d\n", n, *(int *)r);
  return 0;
}
