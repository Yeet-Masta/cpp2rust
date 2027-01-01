// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The variables of the C library.
#define _GNU_SOURCE
#include <errno.h>
#include <math.h>
#include <netinet/in.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/single_threaded.h>
#include <time.h>
#include <unistd.h>
int main(int argc, char **argv) {
  printf("%d %d\n", strcmp(program_invocation_name, argv[0]),
         strchr(program_invocation_short_name, '/') == NULL);
  setenv("TZ", "EST5EDT", 1);
  tzset();
  printf("%s %s %ld %d\n", tzname[0], tzname[1], timezone, daylight);
  printf("%s %ld %d\n", __tzname[0], __timezone, __daylight);
  lgamma(-0.5);
  printf("%d\n", signgam);
  printf("%d %d\n", IN6_IS_ADDR_LOOPBACK(&in6addr_loopback),
         IN6_IS_ADDR_UNSPECIFIED(&in6addr_any));
  printf("%d %d\n", __environ == environ, __environ[0] != NULL);
  printf("%d\n", __libc_single_threaded);
}
