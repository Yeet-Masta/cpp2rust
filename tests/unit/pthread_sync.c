// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <semaphore.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t c = PTHREAD_COND_INITIALIZER;
static pthread_once_t once = PTHREAD_ONCE_INIT;
static pthread_key_t key;
static pthread_rwlock_t rw = PTHREAD_RWLOCK_INITIALIZER;
static int queue[4], head, tail, done;
static _Thread_local int mine = 5;
static sem_t sem;
static pthread_barrier_t bar;
static int inits;
static void init(void) { inits++; }
static void del(void *p) {
  pthread_mutex_lock(&m);
  printf("del %d\n", *(int *)p);
  pthread_mutex_unlock(&m);
  free(p);
}
static void *producer(void *p) {
  (void)p;
  pthread_once(&once, init);
  for (int i = 1; i <= 20; i++) {
    pthread_mutex_lock(&m);
    while (tail - head == 4)
      pthread_cond_wait(&c, &m);
    queue[tail++ % 4] = i;
    pthread_cond_broadcast(&c);
    pthread_mutex_unlock(&m);
  }
  return NULL;
}
static void *consumer(void *p) {
  long sum = 0;
  pthread_once(&once, init);
  (void)p;
  for (int i = 0; i < 20; i++) {
    pthread_mutex_lock(&m);
    while (tail == head)
      pthread_cond_wait(&c, &m);
    sum += queue[head++ % 4];
    pthread_cond_broadcast(&c);
    pthread_mutex_unlock(&m);
  }
  int *k = malloc(sizeof *k);
  *k = 77;
  pthread_setspecific(key, k);
  mine++;
  pthread_exit((void *)(sum + mine));
}
static void *bw(void *p) {
  static int n;
  int *r = p;
  pthread_rwlock_wrlock(&rw);
  n++;
  pthread_rwlock_unlock(&rw);
  *r = pthread_barrier_wait(&bar) == PTHREAD_BARRIER_SERIAL_THREAD;
  pthread_rwlock_rdlock(&rw);
  int v = n;
  pthread_rwlock_unlock(&rw);
  sem_post(&sem);
  return (void *)(long)v;
}
int main(void) {
  pthread_t p, q;
  void *r;
  pthread_key_create(&key, del);
  pthread_create(&p, 0, producer, 0);
  pthread_create(&q, 0, consumer, 0);
  pthread_join(p, &r);
  int joined = r == NULL;
  pthread_join(q, &r);
  printf("%d\n", joined);
  printf("%ld %d %d\n", (long)r, mine, inits);
  pthread_t t[3];
  int s[3];
  pthread_barrier_init(&bar, 0, 3);
  sem_init(&sem, 0, 0);
  for (int i = 0; i < 3; i++)
    pthread_create(&t[i], 0, bw, &s[i]);
  for (int i = 0; i < 3; i++)
    sem_wait(&sem);
  int serial = 0;
  for (int i = 0; i < 3; i++) {
    pthread_join(t[i], &r);
    serial += s[i];
    printf("%ld ", (long)r);
  }
  printf("%d\n", serial);
  struct timespec ts;
  clock_gettime(CLOCK_REALTIME, &ts);
  ts.tv_nsec += 20000000;
  if (ts.tv_nsec >= 1000000000) {
    ts.tv_sec++;
    ts.tv_nsec -= 1000000000;
  }
  pthread_mutex_lock(&m);
  printf("%d\n", pthread_cond_timedwait(&c, &m, &ts) == ETIMEDOUT);
  pthread_mutex_unlock(&m);
  pthread_mutexattr_t a;
  pthread_mutexattr_init(&a);
  pthread_mutexattr_settype(&a, PTHREAD_MUTEX_RECURSIVE);
  pthread_mutex_t rm;
  pthread_mutex_init(&rm, &a);
  pthread_mutex_lock(&rm);
  printf("%d\n", pthread_mutex_trylock(&rm));
  pthread_mutex_unlock(&rm);
  pthread_mutex_unlock(&rm);
  pthread_mutex_destroy(&rm);
  printf("%d %d\n", sem_trywait(&sem), errno == EAGAIN);
  printf("%d\n", pthread_equal(pthread_self(), pthread_self()));
  return 0;
}
