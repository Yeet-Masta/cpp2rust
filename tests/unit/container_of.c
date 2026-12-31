// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct list {
  struct list *next, *prev;
};
struct pt {
  int x, y;
};
struct job {
  char name[8];
  struct list all;
  int prio;
  struct list ready;
  struct pt at;
};
struct owner {
  int tag;
  struct job main;
  struct job more[2];
};
#define container_of(p, t, m) ((t *)((char *)(p) - offsetof(t, m)))
#define list_entry container_of
static void add(struct list *n, struct list *h) {
  n->next = h;
  n->prev = h->prev;
  h->prev->next = n;
  h->prev = n;
}
static void del(struct list *n) {
  n->prev->next = n->next;
  n->next->prev = n->prev;
  n->next = n->prev = n;
}
int main(void) {
  struct list all, ready;
  all.next = all.prev = &all;
  ready.next = ready.prev = &ready;
  for (int i = 0; i < 4; i++) {
    struct job *j = malloc(sizeof *j);
    sprintf(j->name, "j%d", i);
    j->prio = i * i;
    j->at.x = i;
    j->at.y = -i;
    add(&j->all, &all);
    if (i % 2)
      add(&j->ready, &ready);
  }
  struct owner o;
  memset(&o, 0, sizeof o);
  strcpy(o.main.name, "main");
  strcpy(o.more[1].name, "m1");
  o.main.prio = 50;
  o.more[1].prio = 60;
  add(&o.main.ready, &ready);
  add(&o.more[1].ready, &ready);
  struct job arr[3] = {{.name = "a0"}, {.name = "a1", .prio = 9}};
  add(&arr[1].ready, &ready);
  for (struct list *p = ready.next; p != &ready; p = p->next) {
    struct job *j = list_entry(p, struct job, ready);
    j->prio++;
    printf("%s=%d ", j->name, j->prio);
  }
  printf("\n%d %d %d\n", o.main.prio, o.more[1].prio, arr[1].prio);
  int *y = &arr[2].at.y;
  container_of(y, struct pt, y)->x = 12;
  struct pt *pp = &arr[2].at;
  container_of(pp, struct job, at)->prio = 13;
  printf("%d %d\n", arr[2].at.x, arr[2].prio);
  struct list *p = all.next;
  while (p != &all) {
    struct list *n = p->next;
    struct job *j = list_entry(p, struct job, all);
    del(p);
    printf("%s %d,%d ", j->name, j->at.x, j->at.y);
    free(j);
    p = n;
  }
  printf("%d\n", all.next == &all);
  struct owner *ow = container_of(&o.main, struct owner, main);
  ow->tag = 4;
  printf("%d\n", o.tag);
  return 0;
}
