// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <netinet/in.h>
#include <stdio.h>
#include <sys/socket.h>
#include <sys/un.h>
void *malloc(unsigned long);
void *calloc(unsigned long, unsigned long);
void *memcpy(void *, const void *, unsigned long);
void free(void *);
int main(void) {
  int *p = malloc(3 * sizeof(int)), *q = calloc(3, sizeof *q);
  p[0] = 1, p[1] = 2, p[2] = 3;
  memcpy(q, p, 3 * sizeof *q);
  printf("%d %d %d\n", q[0], q[1], q[2]);
  free(p);
  free(q);
  struct sockaddr_un a = {AF_UNIX, "/tmp/x"}, b = {.sun_path = {'a', 'b'}};
  struct sockaddr_in in = {.sin_zero = {1, 2, 3}};
  printf("%s %s %d %d\n", a.sun_path, b.sun_path, in.sin_zero[2],
         in.sin_zero[3]);
  return 0;
}
