// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <arpa/inet.h>

uint32_t f1(uint32_t x) { return ntohl(x); }
uint16_t f2(uint16_t x) { return ntohs(x); }
uint16_t f3(uint16_t x) { return htons(x); }
uint32_t f4(uint32_t x) { return htonl(x); }
int f5(int af, const char *src, void *dst) { return inet_pton(af, src, dst); }
const char *f6(int af, const void *src, char *dst, socklen_t size) {
  return inet_ntop(af, src, dst, size);
}

char *f7(struct in_addr a0) { return inet_ntoa(a0); }

struct in_addr f8(in_addr_t a0, in_addr_t a1) { return inet_makeaddr(a0, a1); }

in_addr_t f9(struct in_addr a0) { return inet_lnaof(a0); }

in_addr_t f10(struct in_addr a0) { return inet_netof(a0); }
