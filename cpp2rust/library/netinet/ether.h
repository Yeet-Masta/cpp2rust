// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions on Ethernet addresses, without a namespace.
#ifndef CPP2RUST_LIBRARY_NETINET_ETHER_H
#define CPP2RUST_LIBRARY_NETINET_ETHER_H

#define ether_ntoa(addr) __system_ether_ntoa(addr)
#define ether_ntoa_r(addr, buf) __system_ether_ntoa_r(addr, buf)
#define ether_aton(asc) __system_ether_aton(asc)
#define ether_aton_r(asc, addr) __system_ether_aton_r(asc, addr)
#define ether_line(line, addr, name) __system_ether_line(line, addr, name)
#define ether_ntohost(name, addr) __system_ether_ntohost(name, addr)
#define ether_hostton(name, addr) __system_ether_hostton(name, addr)
#include_next <netinet/ether.h>
#undef ether_ntoa
#undef ether_ntoa_r
#undef ether_aton
#undef ether_aton_r
#undef ether_line
#undef ether_ntohost
#undef ether_hostton

#ifdef __USE_MISC
#include <ctype.h>
#include <stdio.h>
#include <string.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 33 "netinet/ether.h"
// The end of the address, or null if it isn't one.
static inline const char *__cpp2rust_read_ether(const char *from,
                                                struct ether_addr *to) {
  for (int i = 0; i < 6; ++i) {
    if (!isxdigit((unsigned char)*from)) {
      return NULL;
    }
    int number = 0;
    for (int j = 0; j < 2 && isxdigit((unsigned char)*from); ++j, ++from) {
      int c = tolower((unsigned char)*from);
      number = number * 16 + (c <= '9' ? c - '0' : c - 'a' + 10);
    }
    to->ether_addr_octet[i] = (unsigned char)number;
    if (i < 5 && *from++ != ':') {
      return NULL;
    }
  }
  return from;
}

#ifdef __cplusplus
extern "C" {
#endif
static inline char *ether_ntoa_r(const struct ether_addr *addr, char *buf) {
  const unsigned char *a = addr->ether_addr_octet;
  sprintf(buf, "%x:%x:%x:%x:%x:%x", a[0], a[1], a[2], a[3], a[4], a[5]);
  return buf;
}

static inline char *ether_ntoa(const struct ether_addr *addr) {
  static char buf[18];
  return ether_ntoa_r(addr, buf);
}

static inline struct ether_addr *ether_aton_r(const char *asc,
                                              struct ether_addr *addr) {
  return __cpp2rust_read_ether(asc, addr) ? addr : NULL;
}

static inline struct ether_addr *ether_aton(const char *asc) {
  static struct ether_addr addr;
  return ether_aton_r(asc, &addr);
}

static inline int ether_line(const char *line, struct ether_addr *addr,
                             char *name) {
  line += strspn(line, " \t");
  line = __cpp2rust_read_ether(line, addr);
  if (!line || (*line != ' ' && *line != '\t')) {
    return -1;
  }
  line += strspn(line, " \t");
  size_t size = strcspn(line, " \t\n#");
  if (size == 0) {
    return -1;
  }
  memcpy(name, line, size);
  name[size] = '\0';
  return 0;
}

static inline int ether_ntohost(char *name, const struct ether_addr *addr) {
  FILE *file = fopen("/etc/ethers", "r");
  char line[1024];
  int found = 0;
  while (file && !found && fgets(line, sizeof line, file)) {
    struct ether_addr other;
    found = ether_line(line, &other, name) == 0 &&
            memcmp(&other, addr, sizeof other) == 0;
  }
  if (file) {
    fclose(file);
  }
  return found ? 0 : -1;
}

static inline int ether_hostton(const char *name, struct ether_addr *addr) {
  FILE *file = fopen("/etc/ethers", "r");
  char line[1024];
  char other[1024];
  int found = 0;
  while (file && !found && fgets(line, sizeof line, file)) {
    found = ether_line(line, addr, other) == 0 && strcmp(other, name) == 0;
  }
  if (file) {
    fclose(file);
  }
  return found ? 0 : -1;
}
#ifdef __cplusplus
}
#endif
#endif
#endif
