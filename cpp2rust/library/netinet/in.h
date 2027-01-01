// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The macros that use the members of struct in6_addr, by the names that have
// rules. Without a namespace.
#include_next <netinet/in.h>

#if defined __linux__ && defined IN6_IS_ADDR_UNSPECIFIED &&                    \
    !defined CPP2RUST_LIBRARY_NETINET_IN_H
#define CPP2RUST_LIBRARY_NETINET_IN_H

#ifdef s6_addr32
#undef IN6_IS_ADDR_UNSPECIFIED
#undef IN6_IS_ADDR_LOOPBACK
#undef IN6_IS_ADDR_LINKLOCAL
#undef IN6_IS_ADDR_SITELOCAL
#undef IN6_IS_ADDR_V4MAPPED
#undef IN6_IS_ADDR_V4COMPAT
#undef IN6_ARE_ADDR_EQUAL

#define __CPP2RUST_IN6(a, condition)                                           \
  (__extension__({                                                             \
    const struct in6_addr *__a = (const struct in6_addr *)(a);                 \
    condition;                                                                 \
  }))

#define IN6_IS_ADDR_UNSPECIFIED(a)                                             \
  __CPP2RUST_IN6(a, __a->s6_addr32[0] == 0 && __a->s6_addr32[1] == 0 &&        \
                        __a->s6_addr32[2] == 0 && __a->s6_addr32[3] == 0)
#define IN6_IS_ADDR_LOOPBACK(a)                                                \
  __CPP2RUST_IN6(a, __a->s6_addr32[0] == 0 && __a->s6_addr32[1] == 0 &&        \
                        __a->s6_addr32[2] == 0 &&                              \
                        __a->s6_addr32[3] == htonl(1))
#define IN6_IS_ADDR_LINKLOCAL(a)                                               \
  __CPP2RUST_IN6(a,                                                            \
                 (__a->s6_addr32[0] & htonl(0xffc00000)) == htonl(0xfe800000))
#define IN6_IS_ADDR_SITELOCAL(a)                                               \
  __CPP2RUST_IN6(a,                                                            \
                 (__a->s6_addr32[0] & htonl(0xffc00000)) == htonl(0xfec00000))
#define IN6_IS_ADDR_V4MAPPED(a)                                                \
  __CPP2RUST_IN6(a, __a->s6_addr32[0] == 0 && __a->s6_addr32[1] == 0 &&        \
                        __a->s6_addr32[2] == htonl(0xffff))
#define IN6_IS_ADDR_V4COMPAT(a)                                                \
  __CPP2RUST_IN6(a, __a->s6_addr32[0] == 0 && __a->s6_addr32[1] == 0 &&        \
                        __a->s6_addr32[2] == 0 &&                              \
                        ntohl(__a->s6_addr32[3]) > 1)
#define IN6_ARE_ADDR_EQUAL(a, b)                                               \
  (__extension__({                                                             \
    const struct in6_addr *__a = (const struct in6_addr *)(a);                 \
    const struct in6_addr *__b = (const struct in6_addr *)(b);                 \
    __a->s6_addr32[0] == __b->s6_addr32[0] &&                                  \
        __a->s6_addr32[1] == __b->s6_addr32[1] &&                              \
        __a->s6_addr32[2] == __b->s6_addr32[2] &&                              \
        __a->s6_addr32[3] == __b->s6_addr32[3];                                \
  }))
#endif
#endif
