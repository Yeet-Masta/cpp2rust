// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <netdb.h>

typedef struct addrinfo t1;

int f1(const char *node, const char *service, const struct addrinfo *hints,
       struct addrinfo **res) {
  return getaddrinfo(node, service, hints, res);
}

void f2(struct addrinfo *res) { return freeaddrinfo(res); }

typedef struct hostent t2;

typedef struct servent t3;

typedef struct protoent t4;

struct hostent *f3(const char *a0) { return gethostbyname(a0); }

struct servent *f4(const char *a0, const char *a1) {
  return getservbyname(a0, a1);
}

struct servent *f5(int a0, const char *a1) { return getservbyport(a0, a1); }

struct protoent *f6(const char *a0) { return getprotobyname(a0); }

struct protoent *f7(int a0) { return getprotobynumber(a0); }
