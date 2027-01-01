// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The macros of IPv6 addresses.
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <netinet/in.h>
#include <stdio.h>
#include <string.h>
int main(void) {
  const char *names[] = {
      "::",        "::1",     "fe80::1",    "fec0::1", "::ffff:1.2.3.4",
      "::1.2.3.4", "ff02::1", "2001:db8::5"};
  for (int i = 0; i < 8; ++i) {
    struct in6_addr a;
    inet_pton(AF_INET6, names[i], &a);
    printf("%d%d%d%d%d%d%d%d ", IN6_IS_ADDR_UNSPECIFIED(&a),
           IN6_IS_ADDR_LOOPBACK(&a), IN6_IS_ADDR_LINKLOCAL(&a),
           IN6_IS_ADDR_SITELOCAL(&a), IN6_IS_ADDR_V4MAPPED(&a),
           IN6_IS_ADDR_V4COMPAT(&a), IN6_IS_ADDR_MULTICAST(&a),
           IN6_IS_ADDR_MC_LINKLOCAL(&a));
    printf("%x %x %x %d\n", ntohs(a.s6_addr16[0]), ntohl(a.s6_addr32[3]),
           a.s6_addr[15], IN6_ARE_ADDR_EQUAL(&a, &in6addr_loopback));
  }
  struct in6_addr a = IN6ADDR_LOOPBACK_INIT, b = in6addr_any;
  a.s6_addr32[0] = htonl(0x20010db8);
  a.s6_addr16[2] = htons(7);
  char text[INET6_ADDRSTRLEN];
  puts(inet_ntop(AF_INET6, &a, text, sizeof text));
  puts(inet_ntop(AF_INET6, &b, text, sizeof text));
  struct sockaddr_in6 s = {0};
  s.sin6_addr = in6addr_any;
  printf("%d\n", memcmp(&s.sin6_addr, &in6addr_any, 16));
}
