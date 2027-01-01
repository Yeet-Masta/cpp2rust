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

struct hostent *f8(const void *a0, socklen_t a1, int a2) {
  return gethostbyaddr(a0, a1, a2);
}

struct hostent *f9(const char *a0, int a1) { return gethostbyname2(a0, a1); }

struct hostent *f10(void) { return gethostent(); }

struct servent *f11(void) { return getservent(); }

struct protoent *f12(void) { return getprotoent(); }

typedef struct netent t5;

struct netent *f13(const char *a0) { return getnetbyname(a0); }

struct netent *f14(uint32_t a0, int a1) { return getnetbyaddr(a0, a1); }

struct netent *f15(void) { return getnetent(); }

#ifdef __linux__
typedef struct rpcent t6;

struct rpcent *f16(const char *a0) { return getrpcbyname(a0); }

struct rpcent *f17(int a0) { return getrpcbynumber(a0); }

struct rpcent *f18(void) { return getrpcent(); }

int f19(const char *a0, struct hostent *a1, char *a2, size_t a3,
        struct hostent **a4, int *a5) {
  return gethostbyname_r(a0, a1, a2, a3, a4, a5);
}

int f20(const char *a0, int a1, struct hostent *a2, char *a3, size_t a4,
        struct hostent **a5, int *a6) {
  return gethostbyname2_r(a0, a1, a2, a3, a4, a5, a6);
}

int f21(const void *a0, socklen_t a1, int a2, struct hostent *a3, char *a4,
        size_t a5, struct hostent **a6, int *a7) {
  return gethostbyaddr_r(a0, a1, a2, a3, a4, a5, a6, a7);
}

int f22(struct hostent *a0, char *a1, size_t a2, struct hostent **a3, int *a4) {
  return gethostent_r(a0, a1, a2, a3, a4);
}

int f23(const char *a0, const char *a1, struct servent *a2, char *a3, size_t a4,
        struct servent **a5) {
  return getservbyname_r(a0, a1, a2, a3, a4, a5);
}

int f24(int a0, const char *a1, struct servent *a2, char *a3, size_t a4,
        struct servent **a5) {
  return getservbyport_r(a0, a1, a2, a3, a4, a5);
}

int f25(struct servent *a0, char *a1, size_t a2, struct servent **a3) {
  return getservent_r(a0, a1, a2, a3);
}

int f26(const char *a0, struct protoent *a1, char *a2, size_t a3,
        struct protoent **a4) {
  return getprotobyname_r(a0, a1, a2, a3, a4);
}

int f27(int a0, struct protoent *a1, char *a2, size_t a3,
        struct protoent **a4) {
  return getprotobynumber_r(a0, a1, a2, a3, a4);
}

int f28(struct protoent *a0, char *a1, size_t a2, struct protoent **a3) {
  return getprotoent_r(a0, a1, a2, a3);
}

int f29(const char *a0, struct netent *a1, char *a2, size_t a3,
        struct netent **a4, int *a5) {
  return getnetbyname_r(a0, a1, a2, a3, a4, a5);
}

int f30(uint32_t a0, int a1, struct netent *a2, char *a3, size_t a4,
        struct netent **a5, int *a6) {
  return getnetbyaddr_r(a0, a1, a2, a3, a4, a5, a6);
}

int f31(struct netent *a0, char *a1, size_t a2, struct netent **a3, int *a4) {
  return getnetent_r(a0, a1, a2, a3, a4);
}

int f32(const char *a0, struct rpcent *a1, char *a2, size_t a3,
        struct rpcent **a4) {
  return getrpcbyname_r(a0, a1, a2, a3, a4);
}

int f33(int a0, struct rpcent *a1, char *a2, size_t a3, struct rpcent **a4) {
  return getrpcbynumber_r(a0, a1, a2, a3, a4);
}

int f34(struct rpcent *a0, char *a1, size_t a2, struct rpcent **a3) {
  return getrpcent_r(a0, a1, a2, a3);
}
#endif
