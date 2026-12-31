// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <signal.h>
#include <stdio.h>
#include <unistd.h>
static volatile sig_atomic_t flag;
static volatile int counter = 3;
struct device {
  volatile unsigned status;
  unsigned data;
  volatile unsigned regs[4];
};
static void handler(int s) {
  flag = s;
  counter += 2;
  counter++;
}
int main(void) {
  handler(14);

  while (!flag) {
  }
  printf("%d %d\n", flag == SIGALRM, counter);
  struct device d = {1, 2, {3, 4, 5, 6}};
  struct device *p = &d;
  volatile struct device *q = p;
  p->status |= 6;
  p->regs[2] = p->regs[1] = 9;
  q->data = 7;
  q->data += q->status;
  volatile unsigned *r = p->regs;
  *r++ = 1;
  --*r;
  r[2] <<= 1;
  printf("%u %u %u %u %u %u\n", p->status, d.data, d.regs[0], d.regs[1],
         d.regs[2], *(r + 2));
  volatile int *volatile pp = &counter;
  int old = (*pp)--;
  printf("%d %d %d\n", old, *pp, (counter = 4) + 1);
  volatile double x = 1.5;
  x *= 2;
  printf("%g\n", x);
  volatile _Bool b = 1;
  if (b && !(b = 0))
    printf("%d\n", b);
  return 0;
}
